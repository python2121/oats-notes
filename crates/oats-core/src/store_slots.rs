//! Series slots (schema v13): the weekly slot (local weekday + time) a standing meeting keeps,
//! per project. Six weeks of real calls showed every series the user confirmed keeping its
//! slot, while the meeting link (Teams' landing URL for every call) told them apart not at all.
//!
//! - `node_slots(node_id INTEGER PRIMARY KEY REFERENCES nodes(id) ON DELETE CASCADE, weekday
//!   /* 0 = Monday … 6 = Sunday, local */, minutes /* local minutes after midnight */,
//!   tolerance_min, confirmations, last_episode_id NULL, created_at, updated_at)` — at most
//!   one slot per node.
//!
//! Learned when the user moves a call (a note with meeting-stamped system segments) into a
//! project or topic by hand ([`Store::move_episode`]): the slot of the call's first
//! meeting-stamped line, replacing the node's earlier slot and any OTHER node's slot that
//! overlaps it (the user's latest filing wins). A call moved onto a bare category only clears
//! the overlapping slots. Confirmed ([`Store::note_slot_filing`]) when the brain files the
//! next call by the slot and the previous call it filed that way is still there.

use chrono::{Datelike, Local, TimeZone, Timelike};

use super::{Store, StoreError};

/// How far from the slot's time a call may start and still be in it.
pub const SLOT_TOLERANCE_MIN: u32 = 20;

/// A node's weekly series slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeSlot {
    pub node_id: i64,
    /// Local weekday, 0 = Monday … 6 = Sunday.
    pub weekday: u32,
    /// Local minutes after midnight.
    pub minutes: u32,
    pub tolerance_min: u32,
    /// Times the brain filed a call by this slot and it was left there.
    pub confirmations: i64,
    /// The last call the brain filed by this slot.
    pub last_episode_id: Option<i64>,
    pub created_at: i64,
    pub updated_at: i64,
}

impl NodeSlot {
    /// Whether a call starting at local `(weekday, minutes)` falls in this slot.
    pub fn contains(&self, weekday: u32, minutes: u32) -> bool {
        weekday == self.weekday && minutes.abs_diff(self.minutes) <= self.tolerance_min
    }

    /// "Thursdays around 09:00" (24-hour; for prompts and logs).
    pub fn describe(&self) -> String {
        const DAYS: [&str; 7] = [
            "Mondays",
            "Tuesdays",
            "Wednesdays",
            "Thursdays",
            "Fridays",
            "Saturdays",
            "Sundays",
        ];
        format!(
            "{} around {:02}:{:02}",
            DAYS[(self.weekday as usize).min(6)],
            self.minutes / 60,
            self.minutes % 60
        )
    }
}

/// The local `(weekday 0 = Monday, minutes after midnight)` of a unix-ms instant.
pub fn local_slot_of(at_ms: i64) -> Option<(u32, u32)> {
    let t = Local.timestamp_millis_opt(at_ms).single()?;
    Some((
        t.weekday().num_days_from_monday(),
        t.hour() * 60 + t.minute(),
    ))
}

const SLOT_COLUMNS: &str = "node_id, weekday, minutes, tolerance_min, confirmations, \
                            last_episode_id, created_at, updated_at";

fn row_to_slot(r: &rusqlite::Row<'_>) -> rusqlite::Result<NodeSlot> {
    Ok(NodeSlot {
        node_id: r.get(0)?,
        weekday: r.get::<_, i64>(1)?.clamp(0, 6) as u32,
        minutes: r.get::<_, i64>(2)?.clamp(0, 24 * 60 - 1) as u32,
        tolerance_min: r.get::<_, i64>(3)?.max(0) as u32,
        confirmations: r.get(4)?,
        last_episode_id: r.get(5)?,
        created_at: r.get(6)?,
        updated_at: r.get(7)?,
    })
}

impl Store {
    pub(super) fn ensure_slots_schema(conn: &rusqlite::Connection) -> Result<(), StoreError> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS node_slots (
                 node_id         INTEGER PRIMARY KEY REFERENCES nodes(id) ON DELETE CASCADE,
                 weekday         INTEGER NOT NULL,
                 minutes         INTEGER NOT NULL,
                 tolerance_min   INTEGER NOT NULL DEFAULT 20,
                 confirmations   INTEGER NOT NULL DEFAULT 0,
                 last_episode_id INTEGER,
                 created_at      INTEGER NOT NULL,
                 updated_at      INTEGER NOT NULL
             );",
        )?;
        Ok(())
    }

    /// Every series slot (any order).
    pub fn node_slots(&self) -> Result<Vec<NodeSlot>, StoreError> {
        let mut stmt = self.conn.prepare(&format!(
            "SELECT {SLOT_COLUMNS} FROM node_slots ORDER BY node_id"
        ))?;
        let rows = stmt
            .query_map([], row_to_slot)?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// The node's slot, if it has one.
    pub fn node_slot(&self, node_id: i64) -> Result<Option<NodeSlot>, StoreError> {
        Ok(self
            .node_slots()?
            .into_iter()
            .find(|s| s.node_id == node_id))
    }

    /// The slot (of an existing, unarchived project or topic) a call starting at `at_ms`
    /// falls in: same local weekday, within its tolerance; the nearest wins.
    pub fn slot_at(&self, at_ms: i64) -> Result<Option<NodeSlot>, StoreError> {
        let Some((day, min)) = local_slot_of(at_ms) else {
            return Ok(None);
        };
        let mut found: Vec<NodeSlot> = Vec::new();
        for s in self.node_slots()? {
            if !s.contains(day, min) {
                continue;
            }
            let live = self
                .node(s.node_id)?
                .is_some_and(|n| !n.archived && n.parent_id.is_some());
            if live {
                found.push(s);
            }
        }
        found.sort_by_key(|s| (s.minutes.abs_diff(min), s.node_id));
        Ok(found.into_iter().next())
    }

    /// Learn that the meeting starting at `at_ms` is `node_id`'s series: its slot is set
    /// (replacing an earlier one), and other nodes' slots overlapping it are removed. Returns
    /// the slot.
    pub fn set_node_slot(
        &self,
        node_id: i64,
        at_ms: i64,
        now: i64,
    ) -> Result<Option<NodeSlot>, StoreError> {
        let Some((day, min)) = local_slot_of(at_ms) else {
            return Ok(None);
        };
        self.with_savepoint(|s| {
            s.clear_slots_overlapping(day, min, Some(node_id))?;
            s.conn.execute(
                "INSERT INTO node_slots(node_id, weekday, minutes, tolerance_min, confirmations,
                                        last_episode_id, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, 0, NULL, ?5, ?5)
                 ON CONFLICT(node_id) DO UPDATE SET weekday = ?2, minutes = ?3,
                     tolerance_min = ?4, confirmations = 0, last_episode_id = NULL,
                     updated_at = ?5",
                rusqlite::params![node_id, day, min, SLOT_TOLERANCE_MIN, now],
            )?;
            s.node_slot(node_id)
        })
    }

    /// Remove the slots (of nodes other than `except`) that a call at local `(day, min)`
    /// would fall in. Returns how many went.
    fn clear_slots_overlapping(
        &self,
        day: u32,
        min: u32,
        except: Option<i64>,
    ) -> Result<usize, StoreError> {
        let mut n = 0;
        for s in self.node_slots()? {
            if Some(s.node_id) != except
                && s.weekday == day
                && s.minutes.abs_diff(min) <= s.tolerance_min.max(SLOT_TOLERANCE_MIN)
            {
                n += self
                    .conn
                    .execute("DELETE FROM node_slots WHERE node_id = ?1", [s.node_id])?;
            }
        }
        Ok(n)
    }

    /// The brain filed `episode_id` under `node_id` by the node's slot: when the previous call
    /// it filed that way is still under the node (the user left it alone), the slot gains a
    /// confirmation. The episode becomes the slot's last filing.
    pub fn note_slot_filing(
        &self,
        node_id: i64,
        episode_id: i64,
        now: i64,
    ) -> Result<(), StoreError> {
        let Some(slot) = self.node_slot(node_id)? else {
            return Ok(());
        };
        if slot.last_episode_id == Some(episode_id) {
            return Ok(());
        }
        let left_alone = match slot.last_episode_id {
            Some(prev) => self
                .episode(prev)?
                .is_some_and(|e| e.node_id == Some(node_id)),
            None => false,
        };
        self.conn.execute(
            "UPDATE node_slots SET last_episode_id = ?2, updated_at = ?3,
                 confirmations = confirmations + ?4
             WHERE node_id = ?1",
            rusqlite::params![node_id, episode_id, now, i64::from(left_alone)],
        )?;
        Ok(())
    }

    /// When the call in episode `id` started: its first meeting-stamped system line (`None`:
    /// the note is no call).
    pub fn episode_call_start(&self, id: i64) -> Result<Option<i64>, StoreError> {
        Ok(self.conn.query_row(
            "SELECT MIN(started_at) FROM segments
             WHERE episode_id = ?1 AND source = 'system' AND media_kind = 'meeting'
               AND echo_of IS NULL",
            [id],
            |r| r.get(0),
        )?)
    }

    /// The user filed episode `id` under `node_id` by hand: when it is a call, learn (a
    /// project / topic) or clear (a bare category) the weekly slot. Logged at info.
    pub(super) fn learn_slot_from_move(
        &self,
        id: i64,
        node_id: i64,
        now: i64,
    ) -> Result<(), StoreError> {
        let Some(start) = self.episode_call_start(id)? else {
            return Ok(());
        };
        let Some(node) = self.node(node_id)? else {
            return Ok(());
        };
        if node.parent_id.is_none() {
            if let Some((day, min)) = local_slot_of(start) {
                let n = self.clear_slots_overlapping(day, min, None)?;
                if n > 0 {
                    log::info!("series slots: a call moved to a category cleared {n} slot(s)");
                }
            }
            return Ok(());
        }
        if let Some(slot) = self.set_node_slot(node_id, start, now)? {
            log::info!(
                "series slots: node {node_id} learned the slot {} from a hand move",
                slot.describe()
            );
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::AudioSourceKind;
    use crate::media::MediaClass;
    use crate::store::{EpisodeContent, NodeKind, Origin};

    type R = Result<(), StoreError>;

    /// Local unix ms of 2026-11-`day` at `h:m` (5 Nov 2026 is a Thursday).
    fn at(day: u32, h: u32, m: u32) -> i64 {
        Local
            .with_ymd_and_hms(2026, 11, day, h, m, 0)
            .earliest()
            .map(|t| t.timestamp_millis())
            .unwrap_or_default()
    }

    /// A note at `t`, a call (a meeting-stamped system line) or not.
    fn note(s: &Store, t: i64, call: bool, node: Option<i64>) -> Result<i64, StoreError> {
        let sid = s.begin_session(t, "e")?;
        let source = if call {
            AudioSourceKind::System
        } else {
            AudioSourceKind::Mic
        };
        let r = s.insert_segment_from(sid, t, t + 4_000, "talk", None, source, None)?;
        if call {
            s.set_segment_media(
                r.id,
                Some(MediaClass::Meeting),
                Some("https://teams.cloud.microsoft/"),
            )?;
        }
        let e = s.insert_episode(
            t,
            t + 4_000,
            &EpisodeContent {
                node_id: node,
                ..Default::default()
            },
            1,
        )?;
        s.mark_segments_interpreted(&[r.id], e.id, 2)?;
        Ok(e.id)
    }

    #[test]
    fn a_call_moved_by_hand_teaches_its_project_the_weekly_slot() -> R {
        let s = Store::open_in_memory()?;
        let work = s.categories()?[0].id;
        let dev = s.add_node(Some(work), NodeKind::Project, "Dev call", "", Origin::User)?;
        let eng = s.add_node(Some(work), NodeKind::Project, "Eng call", "", Origin::User)?;
        // a plain conversation teaches nothing
        let chat = note(&s, at(5, 9, 0), false, Some(dev.id))?;
        assert!(s.move_episode(chat, eng.id, 3)?);
        assert!(s.node_slots()?.is_empty());
        // the Thursday 09:00 call moved to Eng call: Eng call meets Thursdays around 09:00
        let call = note(&s, at(5, 9, 2), true, Some(dev.id))?;
        assert!(s.move_episode(call, eng.id, 4)?);
        let slot = s.node_slot(eng.id)?;
        assert_eq!(
            slot.as_ref().map(|s| (s.weekday, s.minutes)),
            Some((3, 9 * 60 + 2))
        );
        assert_eq!(
            slot.map(|s| s.describe()).as_deref(),
            Some("Thursdays around 09:02")
        );
        // next week's call at 08:50 is in it; 09:30, or a Wednesday, is not
        assert_eq!(s.slot_at(at(12, 8, 50))?.map(|s| s.node_id), Some(eng.id));
        assert!(s.slot_at(at(12, 9, 30))?.is_none());
        assert!(s.slot_at(at(11, 9, 0))?.is_none());
        // the user then files the same slot's call under Dev call: the latest filing wins
        let call2 = note(&s, at(12, 9, 0), true, Some(eng.id))?;
        assert!(s.move_episode(call2, dev.id, 5)?);
        assert!(s.node_slot(eng.id)?.is_none());
        assert_eq!(s.slot_at(at(19, 9, 5))?.map(|s| s.node_id), Some(dev.id));
        // a call moved onto a bare category clears the slot it sat in
        let call3 = note(&s, at(19, 9, 0), true, Some(dev.id))?;
        assert!(s.move_episode(call3, work, 6)?);
        assert!(s.node_slots()?.is_empty());
        Ok(())
    }

    #[test]
    fn a_slot_is_confirmed_when_its_last_filing_is_left_alone_and_survives_a_merge() -> R {
        let s = Store::open_in_memory()?;
        let work = s.categories()?[0].id;
        let eng = s.add_node(Some(work), NodeKind::Project, "Eng call", "", Origin::User)?;
        let other = s.add_node(Some(work), NodeKind::Project, "Other", "", Origin::Auto)?;
        s.set_node_slot(eng.id, at(5, 9, 0), 1)?;
        let a = note(&s, at(12, 9, 0), true, Some(eng.id))?;
        s.note_slot_filing(eng.id, a, 2)?;
        let b = note(&s, at(19, 9, 0), true, Some(eng.id))?;
        s.note_slot_filing(eng.id, b, 3)?;
        s.note_slot_filing(eng.id, b, 3)?; // the same filing twice counts once
        assert_eq!(
            s.node_slot(eng.id)?
                .map(|s| (s.confirmations, s.last_episode_id)),
            Some((1, Some(b)))
        );
        // the last filing was moved away by the brain's review: no confirmation next time
        s.set_episode_node(b, Some(other.id))?;
        let c = note(&s, at(26, 9, 0), true, Some(eng.id))?;
        s.note_slot_filing(eng.id, c, 4)?;
        assert_eq!(s.node_slot(eng.id)?.map(|s| s.confirmations), Some(1));
        // merged into a node without a slot: the slot goes with it
        s.merge_nodes(eng.id, other.id)?;
        assert_eq!(s.node_slots()?.first().map(|s| s.node_id), Some(other.id));
        // archived nodes' slots are ignored
        s.set_node_archived(other.id, true)?;
        assert!(s.slot_at(at(26, 9, 0))?.is_none());
        Ok(())
    }
}
