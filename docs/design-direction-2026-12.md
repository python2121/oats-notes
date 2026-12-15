# Design direction, December 2026

The owner's verdict on the UI: functional, but "very overly serious and a bit Windows 3.1".
This note diagnoses why, picks a direction, records the token prototype on the
`explore/visual-flourish` branch, and lists the follow-up changes in priority order.

Constraints that stay: the egui/eframe 0.36 stack, SF Pro from the system (the SwiftInvert
parity in CLAUDE.md "Conventions"), ~0 % idle CPU (finite animations only), and the
narrow-window reflow rules (660×520 must still fit; the kittest
`every_view_fits_a_constrained_window` is the gate).

Renders: `docs/design/<view>-before.png` / `<view>-after.png`, from
`cargo run -p oats-notes -- --selftest out.png --<view>` (Inter, 2× scale, downscaled to
1400 px wide). "After" is the prototype below, not a finished pass.

## 1. Diagnosis: what reads as Windows 3.1

Taken from the before renders (`docs/design/*-before.png`).

1. **One neutral grey, everywhere.** `chrome` 0x2a2a2a against `canvas` 0x1f1f1f with
   `inset` 0x222222 and `field` 0x1e1e1e in between: four surfaces eleven levels apart, all
   pure neutral. The sidebar and the content column barely separate; cards (`inset`) sit
   *lower* than the chrome around them; fields are invisible on the canvas (the calendar
   had to use the button colour for its chips for that reason). Nothing has temperature, so
   the whole window reads as a grey dialog.
2. **A 1 px border on every control.** Pills (Mic / System audio / On a call), every button
   (Show media, Jump to now, Interpret now, Split… · Move to… · Edit · Re-interpret, Today,
   1h · 1d · 1w), the Add-todo fields, the media thumbnail slot (a bordered empty rectangle
   with a ▶), and every calendar cell (`project-before`, `calendar-before`,
   `media-before`). Thirty-five outlined boxes on the calendar alone. Borders are how Win 3.1
   made depth; modern apps make it with fill steps and leave borders to focus rings.
3. **No type scale.** Page titles 15–16 pt medium, body 12.5–13, section labels 11–12:
   everything within 1.3× of everything else. "Work › Export rewrite" (16) is barely bigger
   than a note title (13.5) or a day heading (13.5). Nothing on a page is the thing you look
   at first.
4. **Colour without intent.** One steel-blue accent (0x5b9bd5, the Windows-dialog blue) does
   five jobs: selection fill, links, "on", the most-recent note, the "latest" sidebar path.
   Everything else is grey chips with grey text: a note row carries up to four of them at its
   right edge, so the All notes list reads as a column of grey beads (`notes-before`).
5. **Terminal typography in the chrome.** The status strip is 9.5 pt monospace tertiary (a
   console footer); note rows set their date and time range in monospace; the transcript's
   time column too. Monospace columns are right for alignment, but the strip has no column.
6. **Boxy radii.** Widgets 4 pt, cards 6 pt, windows 6 pt, sidebar rows 4 pt, the selected
   row an accent-at-0.35 slab. The toasts (10 pt, shadow) are the one soft thing in the app.
7. **No identity.** The sidebar starts with the word "Views". The app has an icon
   (`assets/icon_1024.png`) that never appears in the window. Empty states are a tertiary
   sentence ("No projects yet", "Nothing watched yet.").
8. **Small inconsistencies that add to the dated feel**: the calendar struck through a
   completed todo chip (the rule elsewhere is "dimmed, never struck"); the today cell was a
   1.5 px outlined box; the "On a call" pill when disabled is a dimmed bordered box.

What is already good and must be kept: the SF Pro / grade-600 text, the 22–24 pt row
rhythm, the speaker colours (six muted hues), the finite micro-motion (`reveal`, the tick
pop, the completion transition), the toasts, and the reflow discipline.

## 2. Directions considered

**A. Warm paper (Craft / Things 3).** Light-first: off-white canvas, ink text, white cards
with a soft shadow, a warm accent; a dark set derived from it.
*Trade-off:* the biggest visible change and the one the owner would most feel as "a new
app", but it flips the shell's dark-default parity with SwiftInvert and touches every
colour assumption (the "today = pure white" marks, the speaker hues, the toast shadows).
Two theme sets to keep in step from day one.

**B. Tinted dark, depth by fill (Linear / Granola dark).** Keep dark-default; replace the
neutral grey with a warm-neutral ladder of three clearly separated surfaces; drop 1 px
borders in favour of fill differences; borderless tonal pills and chips; a real type scale;
one restrained interactive accent plus a second semantic colour; radii 6 / 10 / 10.
*Trade-off:* least risk, smallest diff, keeps the parity and every existing animation; the
app stays dark, so "warm" has to come from the tint and the one highlight colour, not from a
light page.

**C. Oats brand (B plus identity).** B's ladder, plus a split of `accent` into *accent*
(controls, selection, links) and a new *highlight* (the oat: honey 0xe6b450) for what is
alive — today's notes, the most recent note, the brain at work — and a brand mark in the
sidebar header.
*Trade-off:* the second colour needs discipline (it must never become a control colour),
and the "today = white / latest = accent" marks need re-mapping; otherwise the same cost
as B.

**Chosen: C** (B with the identity pieces). It is the most change per line of diff, it keeps
dark-default and the SwiftInvert parity, and the highlight colour gives the app something
of its own that the accent cannot (blue is every app's blue). The light set is re-tuned in
the same spirit (warm paper) so a toggle still has somewhere to go.

## 3. The prototype (this branch)

Token changes, `crates/oats-ui/src/theme.rs` (`Tokens::dark`):

| token | before | after | why |
|---|---|---|---|
| `canvas` | 0x1f1f1f | 0x1b1a18 | the floor: the content column |
| `chrome` | 0x2a2a2a | 0x252320 | one step up: sidebar, bars, the status strip |
| `inset` | 0x222222 | 0x2d2b27 | two steps up: cards, media slots (was *below* the chrome) |
| `field` | 0x1e1e1e | 0x1f1e1b | text fields sit in the chrome, slightly recessed |
| `button` | 0x343434 | 0x34322d | tonal buttons |
| `button_border` | 0x474747 | 0x3b3934 | a hair above `button`: borders stop drawing the shape |
| `hover` / `pressed` | 0x3d3d3d / 0x454545 | 0x3a3833 / 0x44413b | warm |
| `text` / `secondary` / `tertiary` | e4 / a8 / 7a grey | 0xefebe4 / 0xaca69c / 0x7f7a71 | warm ink |
| `accent` | 0x5b9bd5 | 0x8db4f0 | a lighter, friendlier blue; reads on the warm surfaces |
| `highlight` | — | 0xe6b450 | NEW: the oat. What is new or alive. Never a control colour |
| `danger` | 0xd9534f | 0xe0665f | warmer red |
| widget radius | 4 | 6 | |
| window / menu radius | 6 / 6 | 10 / 8 | |
| `Heading` text style | 15 | 20 | page titles |
| `button_padding.x` | 8 | 10 | |

The speaker palette's blue entry follows the accent; the light set is a warm paper
(0xfbf9f5 canvas, 0xf3f0ea chrome, white cards, accent 0x3b74d4, highlight 0xb8831a).

Widget changes:

- `app.rs::pill`: borderless and tonal — on = accent at 0.22 (0.3 hovered), off = `button`,
  disabled = `button` at 0.5. The status strip is set in the UI face at 10.5 pt on `chrome`
  (was 9.5 pt monospace on `inset`).
- `sidebar.rs`: a brand header (an 18 pt rounded tile in the highlight colour with four
  waveform bars, `brand_mark`, plus "OatsNotes" in the medium face) above "Views"; selected
  rows are accent at 0.2 with 6 pt corners (was 0.35 / 4 pt).
- `notes.rs`: the node path header is 20 pt; cards have 10 pt corners (the flash too).
- `calendar.rs`: cells are `chrome` tiles on the canvas with no stroke; the days outside the
  month are the canvas itself; today is a filled accent disc behind the number; the month
  title is 20 pt; no strikethrough on a completed chip (the app's rule).
- `media.rs`: the thumbnail slot is an `inset` tile without a border, 6 pt corners.
- `todos.rs`: the title is 20 pt. `transcript.rs`: day headings 14 pt.

`cargo fmt --check`, `cargo clippy --workspace --all-targets -D warnings` and every test
crate pass on the branch, including the constrained-window kittest. The one failure is
unrelated and pre-existing: `oats-brain`'s `todos_by_voice::the_two_spoken_examples_become_todos`
hard-codes "Property taxes due 12/12/2026", which became due *today* on 2026-12-12 and now
sorts before the "in 2 days" todo (the test's ordering assertion at line 167). It needs its
own fix (a date relative to the spoken time, or a fixed "now").

Compare `project-before` / `project-after`, `calendar-before` / `calendar-after`,
`listening-before` / `listening-after`, `notes-before` / `notes-after`.

What the prototype does NOT do (and the follow-ups below cover): the highlight colour is
not yet used for today / latest marks or the brain line; chips are still grey beads; the
level meter, the search bar, Preferences and the toasts are untouched; the monospace date
columns stay.

## 4. Follow-ups, in priority order

Sizes: S = under an hour, M = an afternoon, L = a day or more. The first three are the
highest-value changes.

1. **Use `highlight` for what is alive** (M, `sidebar.rs` `Mark`, `notes.rs` `RowMark`,
   `notes.rs::brain_strip`, `app.rs` status line). Today's notes and their sidebar path in
   `highlight` instead of pure white; the most-recent note in `highlight` with a 3 pt dot
   before its title instead of the accent; the brain's "running: interpreting…" line and
   its spinner in `highlight`; "usage $0.04 today" stays tertiary. The accent then means
   only "control / selected / link". Update the two marks tests and CLAUDE.md's "Where
   today's notes went".
2. **Quiet the chips** (M, `notes.rs::chip` / `chip_max` / `topic_chip`, `todos.rs` source
   chips, `calendar.rs` day-panel chips). Three kinds, visibly different: the filing chip
   (the project) as a small accent-tinted pill with a 1 px accent-alpha ring; topic chips as
   plain tertiary text separated by " · " (no pill: they are metadata, not controls; hover
   underlines, click still opens the Topic view); source chips ("voice command", "you") as
   tertiary text in the small style. A note row then carries one pill and a few words, not
   four beads.
3. **Type scale as a rule** (S, `theme.rs` + call sites). Define the scale once in
   `Tokens`: `title` 20 medium (page titles), `heading` 14 medium (day headings, "Completed
   (2)"), `body` 13, `label` 11 medium tertiary (section labels: Next steps / Notes /
   Decisions / Action items), `small` 10.5. Replace the ad-hoc 11 / 11.5 / 12 / 12.5 / 13 /
   13.5 / 15 / 16 literals with those five. Note titles in cards go to `heading`.
4. **Sidebar rows with icons** (M, `sidebar.rs::hover_row`, `header_icon`-style glyphs).
   A 14 pt glyph before each View (waveform, note, calendar, check, play) in
   `text_tertiary`, accent when selected; category rows in the medium face; project rows
   keep the disclosure triangle. Rows 24 pt. The selected row's fill becomes `hover` with
   the label in `text` and an accent 3 pt bar at the left edge (the Linear/Things pattern
   that reads at any width).
5. **Control bar as a listening indicator** (M, `app.rs::control_bar`, `level_meter`).
   One Listen pill with a recording dot that is `highlight` while listening (a finite 0.6 s
   fade-in on start, no pulse); the lane pills as a segmented pair beside it; the level
   meter as 12 thin bars (3 pt wide, 2 pt gaps) in `highlight` with the quiet ones in
   `button`. Still repaints only on `Level` events.
6. **Empty states with a glyph and a sentence** (S, `notes.rs`, `media.rs`, `todos.rs`,
   `calendar.rs`, `sidebar.rs::empty_row`). A 28 pt outlined glyph (the same hand-drawn
   style as `header_icon`) in `text_disabled`, a sentence in `text_secondary`, and the one
   action that gets the user out of it ("Start listening", "Add a todo") as a link. The
   sidebar's "No projects yet" becomes "Projects appear here as notes are filed" at the
   same inset.
7. **Note cards: header band and a left rule** (M, `notes.rs::episode_card`). The card's
   title row on a slightly lighter band (`inset` + 3 %), the filing pill at its right end
   instead of in the meta line; a 2 pt `highlight` rule at the card's left for today's
   notes. The Split… · Move to… · Edit · Re-interpret buttons become a `…` menu plus
   `Edit` on hover only (they are the loudest thing on the page and used rarely).
8. **Calendar polish** (S, `calendar.rs`). Weekday header in `label` style; event chips
   with a 3 pt accent bar at the left instead of a full tint; a completed todo chip at 50 %
   with the tick glyph; the selected tile gets a 1 px accent-alpha ring (the one place a
   ring is right); weekends' numbers in `text_tertiary`.
9. **Transcript rows** (S, `transcript.rs`). The time column in the UI face's tabular
   figures (SF Pro has `tnum`; add the feature in `install_fonts`, or keep Hack only for
   the column) and the speaker tag as a 2 pt coloured bar at the row's left plus the name
   in that colour, instead of a filled pill under the time.
10. **Toast and pop-up family** (S, `toast.rs`, `notes.rs::confirm_delete_popup`,
    `merge.rs`). All pop-ups take the toast card's recipe (10 pt corners, `chrome` + 1 px
    `button_border`, the popup shadow) and a 0.18 s `cubic_out` scale-in from 0.96 on open
    (finite; no change at rest).
11. **Preferences as a sheet** (M, `app.rs` preferences window). Group boxes (`inset`,
    10 pt) per section (You · Listening · Media · Apps · Speakers) with the explanations as
    `small` tertiary text under each control instead of paragraphs; the Apps table on a
    tile with zebra rows at `hover` 50 %.
12. **Light theme switch** (L, `theme.rs`, `app.rs`, prefs). Preferences "Appearance:
    System / Dark / Light" persisted in `AppPrefs`; follow the system via eframe's
    `system_theme`; `Tokens::light` is already re-tuned here. Needs a selftest flag
    (`--light`) and the kittest run on both sets.
13. **The app icon in the window title / About** (S, `native_menu.rs`, `sidebar.rs`). Paint
    the brand mark from the same four-bar design as `scripts/generate_icon.swift`, and keep
    the two in step (one source of the bar heights).

Not proposed: gradients, blur / vibrancy (no continuous cost, but egui has no backdrop
blur and a faked one reads worse than none), illustrations as raster assets (they would be
the only non-vector thing in the app and would not follow the theme), or any animation
that runs while nothing changes.

## 5. What shipped (2026-12-13, commits ced52e5 → 405d3f7 on `explore/visual-flourish`)

The owner's verdict on the prototype was "a step in the right direction, but more
PLAYFUL, not just calmer". The full pass built on it. Everything below is finite: nothing
repaints while nothing changes (kittest zeroes `animation_time`, so the gate runs
motion-free; the app's idle is unchanged).

**The honey highlight marks what is alive** (follow-up 1, as planned). Today's notes and
their sidebar path, the most recent note (honey plus a 3 pt dot before its title), the
listening dot, the brain's running line and spinner, the "edited" chip, the level meter's
speech colour. The accent now means control / selection / link only. The marks tests and
CLAUDE.md follow.

**The oat has a face** (follow-up 13, and more than planned). `crates/oats-ui/src/oat.rs`:
one painter (`oat::paint`) with one source of the proportions (`BARS`, `ASPECT`, `TILT`,
eye and mouth positions) — a rounded, slightly tilted oat with two eyes and the four
waveform bars as its voice. Used as the sidebar brand mark (`oat::mark`), in every empty
state (`oat::empty_state`: All notes with a "Start listening" link while idle, transcript,
media, todos, topic, search with no matches) and as the app icon: `scripts/generate_icon.swift`
now draws the same character on a warm charcoal tile; its constants are hand-copied from
`oat.rs` with a comment saying so (the Swift script cannot read the Rust file — keep them
in step by hand).

**Round and loose** (follow-up 3 and the owner's item 3). The five-step type scale
(`theme::scale`: 20 / 14 / 13 / 11 / 10.5) replaced every size literal in the UI crate;
cards are 12 pt (`CARD_RADIUS`), rows 7 pt (`ROW_RADIUS`); checkboxes are circles that
fill with the accent and pop the tick in (`widgets::check_box`); chips are true pills;
item spacing 6 × 5, button padding 10 × 4.

**Quiet chips** (follow-up 2): the filing chip is the one pill (accent-ringed), topic chips
are small tertiary text (accent on hover, still a click to the Topic view), source chips
("voice command", "you") are plain small text, "rev N" / "edited" are small text.

**Sidebar** (follow-up 4): a glyph per view (waveform, note, calendar, check, play) in
tertiary, accent when selected; the selected row is an accent 0.16 fill with a 3 pt accent
bar at the left; category rows in the medium face; disclosure triangles rotate over 0.15 s
(`widgets::disclosure`); "No projects yet" became "Nothing filed here yet".

**Control bar** (follow-up 5, partly): the listening dot sits before the lane pills, honey
while listening, with a halo while a segment is open (the 0.35 s breath per `Level` event shipped first and was pulled the next day: on a call it pulsed continuously and distracted); the pills are borderless
tonal; the level meter keeps its single bar (the 12-bar meter was not built — the bar
already repaints only on `Level` events and carries the "alive" signal).

**Note cards** (follow-up 7, partly): the title row sits on a tinted header band with the
filing pill in its meta line; a note the brain just filed slides into the sidebar layer and
the list from a closed slot with a honey glow fading over 1 s (`widgets::born`,
`widgets::reveal_from_closed`); the left rule for today's notes and the "…" menu were not
built (the four header buttons stay — they are the brain's and the editor's controls, and
hiding them behind hover would lose discoverability).

**Calendar** (follow-up 8, as planned): weekday header in the label style, event chips with a
3 pt accent bar on a 0.12 tint, completed todo chips at 50 % with a painted tick, a 1 px
accent 0.5 ring on the selected tile, weekend numbers tertiary, 2 pt more gap between tiles.

**Transcript rows** (follow-up 9, partly): a 2 pt voice-coloured bar at the row's left and
the speaker tag as text in that colour (no pill; a tentative match is the same text and bar dimmed to 30 % — well under half, so a guess reads as one at a glance);
new live rows fade and slide up 4 pt over 0.2 s (`widgets::slide_in`). Tabular figures were
NOT done: egui has no OpenType feature control, so the time column stays in the mono face.

**Pop-ups** (follow-up 10, partly): toasts, the merge pop-ups, the delete confirmation and
the Preferences sheet scale in from 0.96 over 0.18 s (`widgets::pop_in`) on the shared card
recipe (12 pt corners, chrome + 1 px border, the popup shadow). egui's own context menus
and combo pop-ups do NOT scale in: they are drawn inside egui, which exposes no hook for a
layer transform on its menu areas; a fork of the menu code was not worth it.

**Preferences as a sheet** (follow-up 11, as planned): inset tiles per section (You ·
Listening · Media · Apps · Speakers), small tertiary explanations under the controls (the
long ones as hover text), zebra Apps rows, a 20 pt medium title. Kept compact so the Apps
rows stay in view at the kittest rig's height.

**Light theme** (follow-up 12, done last, and it fits): Preferences ▸ You ▸ Appearance
(System / Dark / Light), `AppPrefs::appearance`, `theme::Appearance::tokens` +
`apply_appearance` once per frame (a compare; the set is re-installed only on change; System
follows egui's reported system theme), `--selftest --light`, and the narrow-window kittest
runs every view in both sets. `docs/design/project-light-after.png` and
`listening-light-after.png` show it.

**Animations** (the owner's items 4–10): 4 listening breath ✓ then removed (too much on a call; the dot is steady);
5 transcript lines arriving ✓; 6 a note being born ✓ (sidebar row and list row; the card
glows when it is open); 7 completion confetti ✓ — six honey particles for 0.4 s
(`widgets::burst` / `paint_confetti`, on a foreground layer) when the LAST open action item
of a note or the last open todo is ticked; 8 pop-ups ✓ (egui's own menus excepted, above);
9 disclosure triangles ✓; 10 count tick-ups ✓ (`widgets::tick_up`: the status strip's
segment count and "Show N low-signal" roll over 0.3 s; the count may roll up from 0 once at
startup).

**Changed from the plan.** The level meter stays a bar (5). The card's "…" menu and the
left rule (7) were dropped. Tabular figures (9) are not possible in egui. egui's context
menus do not pop in (8 / 10). The sidebar empty row reads "Nothing filed here yet" rather
than the longer sentence proposed (6). Empty states use the oat character rather than a
28 pt outlined glyph (6).

**After images** (`docs/design/*-after.png`, 1400 px): listening, notes, project, calendar,
todos, toast, media, prefs, search, narrow-project (660 × 520), project-light,
listening-light. The `*-before.png` files are the pre-pass renders for comparison.
