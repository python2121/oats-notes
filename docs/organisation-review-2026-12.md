# How the brain organises notes: review, December 2026

A look at how the brain builds and keeps the category → project → topic tree, using six weeks
of real data (29 Oct – 10 Dec 2026). The survey ran on a read-only copy of the live database.
This doc gives counts and patterns. It quotes note titles only where a case needs one, and it
leaves personal content out.

## The data set

| | count |
|---|---|
| transcript segments (non-echo) | 7 896 (3 687 unfiled, 1 292 on a bare category, 2 917 on a project) |
| conversation notes | 133: 26 real, 107 low-signal (32 of those are "Fragments" filed without a call) |
| media notes | 105 (they live in the Media view, with no node) |
| categories / projects / topics | 3 / 13 (8 auto, 5 user) / **0** |
| real notes per project | 0–5 (median 1) |
| notes the user moved by hand | **6 of 26 real notes (23 %)**, 7 moves |
| notes the user edited | 8 |
| brain runs | interpret 165 ($5.44), review 21 ($0.51), categorise 418 ($0.40), reorganise 8 ($0.37); 2 failures (both cancelled) |
| action items | 114 on conversation notes. 46 cross-filed to another project. Most are ticked done. |

The tree is small, and so far it is not sprawling. The problems are wrong filings, not too
many nodes.

## Findings

### 1. The series rule matched every Teams call as the same meeting (main cause of hand moves)

Every one of the 6 notes the user moved by hand touched the series logic:

| brain filed under | user moved to | what went wrong |
|---|---|---|
| Development team call (×3, Thursday 09:00 calls) | Engineering team call (a project the user created) | a different standing meeting was filed in the Thursday 14:30 series |
| Development team call → (review) Commerce project | Finance Team (the user created it) | a Monday 09:00 check-in was filed under another series, then pulled out by topic |
| Finance Team | Mercer project (the user created it) | a one-off call was filed as part of a series |
| Commerce project | Battery supply (the user created it) | a vendor series had no home yet |

Root cause: `series_hint` keys a series on the call's meeting URL. Teams in the browser shows
the same landing URL for every call: `https://teams.cloud.microsoft/` covers 3 791 of the
4 266 meeting-stamped segments. So every Teams call after the first day got `series: true`,
listed with the five most recent calls of any kind as "earlier notes of this meeting". The
model was told that an engineering call, a finance check-in and a one-off pricing call were
all the development call. Only the Google Meet link (one personal call) names a meeting.

The data shows the real series signal plainly: **the weekly slot**. Thursday 09:00 = the
engineering call (3 of 3 user-confirmed). Thursday 14:30 = the development call (4 of 4).
Monday 09:00 = the finance check-in (2 of 2). The 1:1 sits on Mondays, mid to late afternoon.
4 of the 5 user-created projects are homes for a standing meeting the brain had confused.

### 2. The review re-filed a note the user had just moved, and pulled series notes out by topic

- The review `set_node` moved a Thursday 09:00 call from the project the user had just moved
  it to back to "Commerce project". Its reason: "content is mainly Commerce construction". The
  user moved it back the next day.
- An earlier review moved the Monday finance check-in from its series to "Commerce project",
  because the check-in was "largely about Commerce". The user then created "Finance Team" and
  moved it there.

The review prompt does not state the series rule. It sees a note about Commerce and files it
under Commerce, which undoes exactly what the series rule is for. The items already carry the
per-project filing: the series notes cross-file 25 of 28, 13 of 17 and 5 of 19 of their items.

### 3. Review merges lost a call, and two "placeholder" actions did damage

- A 27-minute call (173 segments, 124 of them meeting-stamped) was interpreted as low-signal
  ("Starting a … call": people joining and small talk at the start). The review then merged
  the real second half into it ("the later one is folded into the earlier one"). The survivor
  kept the low-signal flag, no node and the opener's title. The call disappeared from every
  project page. The project created for it is now empty (0 notes). This is also the only
  empty project in the tree.
- `merge_episodes` only moves segments. The survivor's summary, title and items still describe
  half the conversation, and the merged-away note's action items are gone from the note view.
  This happened in 3 conversation merges.
- The review schema is strict (every field is required). Twice the model emitted filler
  actions with "placeholder" in the reason, and both were applied. One marked a real reminder
  note low-signal ("Skip: keep. (placeholder)"). The other merged a Formula 1 podcast into an
  Energy Management call.

### 4. The review spent its effort on media

Of the review's 50 applied actions, 26 marked media notes low-signal. That changes nothing, because
media notes live in the Media view. Another 16 merged split copies of the same video (between
29 Oct and 3 Nov, before the cutter kept one media item together; none since). Review inputs
reached 37–51 episodes a day, mostly media.

### 5. Low-signal marking: accurate, with one blind spot

107 of 133 conversation notes are low-signal: background TV and videos on the mic before media
detection, household chatter, video games, fragments. A spot check found them right, with two
exceptions. One is the call above, judged low-signal from its opening. The other is the
placeholder mark.

### 6. Reorganise tier: harmless and nearly idle

8 runs. They set 3 descriptions and made no merges, renames, moves or archives. That is right
for a 13-project tree. It did not notice the empty project (the tree's only empty node, which
is still under a week old).

### 7. Smaller observations

- **Topics as tags barely repeat.** There are 116 tag uses over 26 real notes, with 107
  distinct tags. Tag search ("Tagged …") therefore finds one note almost every time. The
  interpret prompt never sees the tags already in use.
- **The topic level is unused**: 0 topics after six weeks. Projects alone cover this user's
  needs. Nothing pushes for topics, and nothing should.
- **Categories** hold up: Work holds 24 of the 26 real notes and Personal holds one project.
  Admin is empty: so far nothing in this data needed it.
- **Categorisation (tier 0)** made 418 runs for $0.40. It puts segments on a bare category
  1 292 times. Its only consumer is a node page's "Show transcript", which the interpretation
  re-files anyway. It is cheap but adds little.
- **Bug:** one user-created project has `created_at = 0` (shows as 1970). Some node-creation
  path doesn't stamp the time.
- **Unrelated time-bomb:** `tests/todos_by_voice.rs` hard-coded 12 Dec 2026 as a future date.
  It failed today. The date is moved to 2036 on this branch.

## Proposals, in priority order

✅ = prototyped on this branch with tests (`./ci.sh` green). Costs are S/M/L.

| # | change | evidence | expected effect | cost | where |
|---|---|---|---|---|---|
| 1 ✅ | **A series key must name a meeting.** `episodes::meeting_key_is_specific`: a link whose path is empty or `/` (query and fragment ignored), or an empty key from a desktop app, identifies nothing. For those calls, `series_hint` falls back to **`series_slot_hint`**: real notes from the same local weekday and time (±20 min) on each of the last 4 weeks, with where they are filed, phrased as `series: maybe` ("if it is the same meeting…"). The prompt's series rule accepts it and says two standing meetings are different series even when they discuss the same projects. | §1: 6/6 hand moves; 89 % of call segments share one URL | ends the "every Teams call is the dev call" mis-filing. The slot alone would have pointed each of the 3 Thursday 09:00 calls at the engineering series, and the Monday check-in at its own | S | `episodes.rs`, `interpret.rs`, `prompts/interpret.system.md` |
| 2 ✅ | **Where the user filed a note is final.** `Store::episode_filed_by_user`: the newest not-undone `episode_move` put the note where it is now (an undo or a later re-file ends the pin). The review's `set_node` skips such notes. A revision (`apply_interpretation` with a prior) keeps the node and proposes no project. | §2: the review undid a hand move | no more fighting the user | S | `store.rs`, `interpret.rs` |
| 3 ✅ | **Review guards.** (a) Placeholder actions (reason contains "placeholder" or starts with "skip") are dropped. (b) A merge of a real note and a low-signal one keeps the REAL note, swapping the model's direction if needed. (c) No merge touches a hand-edited note. (d) A conversation merge queues `Rewrite(survivor)` (`apply_review_full` → `ReviewOutcome::rewrite`; the scheduler queues it as a hand merge does), so the note describes the whole conversation. (e) Media notes are not sent to the review, and `mark_low_signal` skips them. | §3, §4 | no lost calls, no orphaned items, review inputs shrink from ~40 to ~3 episodes a day. One rewrite costs about $0.08 per merge (3 merges in 6 weeks) | S | `interpret.rs`, `scheduler.rs` |
| 4 ✅ | **Prompt wording.** The review states the series rule (never move a note out of a series project because its content is mostly one subject; items already carry that), says "every action is applied, no placeholders", and says never merge TV or podcasts into a conversation. The interpret prompt says a known call is never low-signal because of its opening. Reorganise never merges a series project with a subject project or two standing meetings, and treats a project with no notes after a week as a merge or archive candidate. | §2, §3, §5, §6 | backs up 1–3 in the model's judgement | S | `prompts/review.system.md`, `interpret.system.md`, `reorganise.system.md` |
| 5 ✅ | **A code guard for long calls.** If a chunk has a known meeting and ≥ ~5 min of `them:` speech, and the model says `low_signal`, keep it as a conversation (or re-ask once with a note to that effect) and log it. | §3: a 27-min call marked low-signal | the prompt rule (4) plus a backstop | S | `interpret.rs` (`apply_interpretation`) |
| 6 ✅ | **Mark the user's own projects in the tree the interpreter sees** (`render_tree` without usage: append "· yours" for `created_by = user`), and say in the prompt that these are deliberate homes, often the user's names for a series. | 4/5 user projects are series homes created to correct the brain | the model prefers the user's structure | S | `interpret.rs::render_tree`, `interpret.system.md` |
| 7 ✅ | **Learn series slots from the user.** When the user moves a call into a project, remember the weekday + time slot on the node (`nodes.series_slot`, or a `meta`-like side table). Then file the next call in that slot under it *before* the model is asked, with the model still free to override, and say so in the hint. | §1 regularity: 9/9 user-confirmed series notes keep their slot | deterministic series filing after one correction | M (schema v13) | `store.rs`, `interpret.rs`, `scheduler.rs` |
| 8 ✅ | **Reuse tags.** Give the interpret prompt the 40 most used tags (`Store::search_tags` exists) with "reuse an existing tag when one fits". | §7: 107 distinct tags over 116 uses | tag views become useful | S | `interpret.rs`, `interpret.user.md` |
| 9 | **A pure duplicate-name pass before the model** (reorganise): pairs of active projects whose `name_key` is a prefix or substring of the other's, or within edit distance 2, listed in the reorganise prompt as "possible duplicates". | none yet: no duplicates in this data | cheap insurance once the tree grows | S | `interpret.rs` |
| 10 ✅ | **Reconsider segment categorisation** (tier 0, 418 runs). Either stamp segments with their episode's node when they are interpreted and skip the categorise call, or keep it only for segments the interpreter left unfiled. | §7 | fewer calls, same pages | M | `scheduler.rs`, `interpret.rs` |
| 11 | Fix the node `created_at = 0` path. | §7 | correct "created" dates for reorganise | S | node creation in `oats-ui` / `store.rs` |

Things deliberately NOT proposed: a minimum-notes rule before creating a project, and a
stale-project archive rule. With 13 projects, a median of one note each, and every one-note
project a real one-off matter, either rule would hide real work today. They are worth a second
look past roughly 40 projects.

## What changed on this branch

- `crates/oats-brain/src/episodes.rs`: `meeting_key_is_specific` (+ test).
- `crates/oats-brain/src/interpret.rs`: `series_hint` falls back to `series_slot_hint` for
  non-identifying links. `ReviewOutcome`, `apply_review_full` and `is_placeholder_action`,
  with the merge, set_node and low-signal guards. Revisions keep hand filing. Tests for the
  review guards and the revision pin.
- `crates/oats-brain/src/scheduler.rs`: the review skips media and queues rewrites after merges.
- `crates/oats-core/src/store.rs`: `Store::episode_filed_by_user` (+ test).
- `crates/oats-brain/tests/items.rs`: weekly-slot series test.
- Prompts: review, interpret and reorganise wording as in proposal 4.
- `crates/oats-brain/tests/todos_by_voice.rs`: date moved out of the past.

None of it has run against the real CLI. Every brain test uses the fake `claude`. The effect on
filing has to be watched over the next few weeks of calls. The check: how often `episode_move`
appears in `changes` for real notes (currently 23 %).

## Follow-up (2026-12-13): proposals 5, 6, 7, 8 and 10 built

- **5**: `interpret::call_too_long_for_low_signal`. A known call with ≥ 5 min of `them:`
  speech is never stored as low-signal. The override is logged at info. No re-ask.
- **6**: `render_tree` appends ` · yours` to user-created projects and topics. The interpret,
  review and reorganise prompts say these are deliberate homes.
- **8**: `Store::top_tags` feeds the 40 most used tags into a "Tags already in use" section of
  the interpret prompt.
- **10**: the tier-0 categorise job is gone (prompts, request builder, scheduler path). A
  note's segments now take its node whenever the note is interpreted, re-filed, revised,
  merged or split. The `categorised` column stays.
- **7**: schema v13 `node_slots`, built further than first proposed:
  - A call the user moves by hand teaches its project its weekly slot.
  - The next call in that slot is pre-filed there, through a `slot:` hint. The model can file
    it elsewhere only by giving a `filing_reason`.
  - Each slot filing the user leaves alone adds a confirmation.

Still open: 9 (a duplicate-name pass before reorganise) and 11 (the `created_at = 0` path).

