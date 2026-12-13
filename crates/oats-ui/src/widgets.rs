//! Small shared widgets whose job is alignment: a checkbox centred on the first line of the
//! text beside it, and the cap-height centre that both use; and the reflow helpers every view
//! uses so a narrow window wraps or truncates instead of running off the right edge
//! ([`inset_wrapped`], [`truncated_galley`]).

use egui::{Color32, FontId, Rect, Response, Ui, UiBuilder, pos2, vec2};

/// The cap-height centre of one line of `font`, measured from the top of its row (points).
/// Read from the laid-out glyph of "H", so it holds for any face (SF Pro, Inter).
pub fn cap_center(ui: &Ui, font: &FontId) -> f32 {
    ink_center(ui, "H", font).unwrap_or(font.size * 0.6)
}

/// The vertical centre of the ink of `glyph` (its first character) set in `font`, measured
/// from the top of its row (points). `None` for a glyph without ink.
pub fn ink_center(ui: &Ui, glyph: &str, font: &FontId) -> Option<f32> {
    let galley = ui
        .ctx()
        .fonts_mut(|f| f.layout_no_wrap(glyph.to_owned(), font.clone(), Color32::WHITE));
    galley
        .rows
        .first()
        .and_then(|r| {
            r.glyphs
                .first()
                .map(|g| r.pos.y + g.pos.y + g.uv_rect.offset.y + g.uv_rect.size.y / 2.0)
        })
        .filter(|y| y.is_finite() && *y > 0.0)
}

/// Paint `glyph` in `font` so the centre of its ink sits at `center` (x: its advance width
/// centred). For icon-like characters ("×") that must line up with a line of text.
pub fn paint_glyph_centered(
    ui: &Ui,
    center: egui::Pos2,
    glyph: &str,
    font: &FontId,
    color: Color32,
) {
    let galley = ui
        .ctx()
        .fonts_mut(|f| f.layout_no_wrap(glyph.to_owned(), font.clone(), color));
    let dy = ink_center(ui, glyph, font).unwrap_or(galley.size().y / 2.0);
    let pos = pos2(center.x - galley.size().x / 2.0, center.y - dy);
    ui.painter().galley(pos, galley, color);
}

/// A checkbox for a row whose text is set in `font`: it takes a slot as tall as one line of
/// that font (so a label beside it, top- or centre-aligned, starts on the same top) and paints
/// the box centred on the line's cap height. True in `changed()` when the user toggled it.
///
/// The tick pops: on the change to checked the check mark scales in over [`TICK_POP`] with a
/// slight overshoot (`back_out`) and settles; unchecking fades it out over [`TICK_FADE`]. At
/// rest (and with motion off) it is egui's own `Checkbox`, pixel for pixel.
pub fn check_box(
    ui: &mut Ui,
    checked: &mut bool,
    font: &FontId,
    key: impl std::hash::Hash + std::fmt::Debug,
) -> Response {
    let row_h = ui.ctx().fonts_mut(|f| f.row_height(font));
    let cap = cap_center(ui, font);
    let side = ui.spacing().interact_size.y;
    let (slot, _) = ui.allocate_exact_size(vec2(side, row_h), egui::Sense::hover());
    let box_rect =
        Rect::from_center_size(pos2(slot.center().x, slot.top() + cap), vec2(side, side));
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(box_rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
    );
    child.spacing_mut().interact_size.y = side;
    // What egui's `Checkbox::without_text` allocates (an `interact_size` square, the icon at
    // its left) and paints (its `checkbox_style`), drawn here by hand from the same style
    // values, so ONE painting path serves rest and motion: the mark is scaled in / faded out
    // in place, with nothing swapped underneath it (a second, bare checkbox under a painted
    // mark flickered at both ends and the mark landed elsewhere).
    let (rect, mut resp) = child.allocate_exact_size(egui::Vec2::splat(side), egui::Sense::click());
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let enabled = child.is_enabled();
    let now_checked = *checked;
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, now_checked, "")
    });
    let ctx = child.ctx().clone();
    let time = match (motion(&ctx), *checked) {
        (false, _) => 0.0,
        (true, true) => TICK_POP,
        (true, false) => TICK_FADE,
    };
    // linear progress; the easing is applied when painting (`back_out` overshoots past 1).
    // Keyed on the ITEM (`key`), not on the widget's positional id: when a row's slot goes
    // away every checkbox below it takes the next id, and an unchecked box inheriting a
    // checked one's state flashed a fading mark.
    let p = ctx.animate_bool_with_time(egui::Id::new(("tick-pop", key)), *checked, time);
    if !child.is_rect_visible(rect) {
        return resp;
    }
    let cs = child
        .style()
        .checkbox_style(&egui::widget_style::Classes::default(), resp.widget_state());
    let t = crate::theme::Tokens::get(&ctx);
    // a round box: a ring at rest that fills with the accent when checked, the tick in the
    // canvas colour on it (egui's own square checkbox is replaced on purpose)
    let big = Rect::from_center_size(rect.center(), egui::Vec2::splat(cs.checkbox_size));
    let small = Rect::from_center_size(big.center(), egui::Vec2::splat(cs.check_size * 0.9));
    let (scale, alpha) = if *checked {
        (egui::emath::easing::back_out(p), 1.0)
    } else {
        (1.0, p)
    };
    let radius = big.width() / 2.0;
    let ring = if resp.hovered() {
        t.text_secondary
    } else {
        t.text_tertiary.gamma_multiply(0.8)
    };
    let ring = if enabled { ring } else { t.text_disabled };
    child
        .painter()
        .circle_stroke(big.center(), radius - 0.75, egui::Stroke::new(1.5, ring));
    if alpha > 0.0 {
        let fill = (if enabled { t.accent } else { t.text_disabled }).gamma_multiply(alpha);
        child.painter().circle_filled(big.center(), radius, fill);
    }
    if scale > 0.0 && alpha > 0.0 {
        let ink = if t.dark { t.canvas } else { Color32::WHITE };
        let mut stroke = egui::Stroke::new(1.8, ink);
        stroke.color = stroke.color.gamma_multiply(alpha);
        let small = Rect::from_center_size(small.center(), small.size() * scale);
        child.painter().add(egui::Shape::line(
            vec![
                pos2(small.left(), small.center().y + small.height() * 0.05),
                pos2(
                    small.center().x - small.width() * 0.1,
                    small.bottom() - small.height() * 0.1,
                ),
                pos2(small.right(), small.top() + small.height() * 0.1),
            ],
            stroke,
        ));
    }
    resp
}

/// The tick's pop when a box is checked (seconds, `back_out`).
pub const TICK_POP: f32 = 0.15;
/// The tick's fade when a box is unchecked (seconds, linear).
pub const TICK_FADE: f32 = 0.1;

/// [`pop_in`]'s time (seconds, `cubic_out`).
pub const POP_IN: f32 = 0.18;

/// Scale a pop-up's layer in from 0.96 around `rect`'s centre over [`POP_IN`] after it is
/// first laid out (`id` keys the start time, forgotten when the pop-up is not drawn for a
/// frame), and fade the layer's content through the returned opacity (`1.0` once settled;
/// pass it to `ui.set_opacity`). Nothing moves with [`motion`] off, and nothing repaints
/// once the pop-up has settled.
pub fn pop_in(ctx: &egui::Context, layer: egui::LayerId, id: egui::Id, rect: Rect) -> f32 {
    if !motion(ctx) {
        return 1.0;
    }
    let now = ctx.input(|i| i.time);
    let frame = ctx.cumulative_frame_nr();
    let key = id.with("pop-in");
    let (start, _seen) = ctx
        .data(|d| d.get_temp::<(f64, u64)>(key))
        .filter(|(_, seen)| seen + 1 >= frame)
        .unwrap_or((now, frame));
    ctx.data_mut(|d| d.insert_temp(key, (start, frame)));
    let t = ((now - start) / f64::from(POP_IN)).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        let e = egui::emath::easing::cubic_out(t);
        let s = 0.96 + 0.04 * e;
        let c = rect.center().to_vec2();
        ctx.set_transform_layer(
            layer,
            egui::emath::TSTransform::from_translation(c)
                * egui::emath::TSTransform::from_scaling(s)
                * egui::emath::TSTransform::from_translation(-c),
        );
        ctx.request_repaint();
        (0.3 + 0.7 * e).min(1.0)
    } else {
        1.0
    }
}

/// [`tick_up`]'s time (seconds, `cubic_out`).
pub const TICK_UP: f32 = 0.3;

/// A count that rolls to its new value: the number to DISPLAY for `target` this frame. The
/// first sight of `id` shows `target` at once; a later change rolls from the number shown
/// over [`TICK_UP`] (a change mid-roll continues from where the roll was). Repaints only
/// while rolling.
pub fn tick_up(ctx: &egui::Context, id: egui::Id, target: i64) -> i64 {
    #[derive(Clone, Copy)]
    struct Roll {
        from: f64,
        target: i64,
        start: f64,
    }
    let key = id.with("tick-up");
    if !motion(ctx) {
        return target;
    }
    let now = ctx.input(|i| i.time);
    let mut roll = ctx.data(|d| d.get_temp::<Roll>(key)).unwrap_or(Roll {
        from: target as f64,
        target,
        start: now - f64::from(TICK_UP),
    });
    let shown_of = |r: &Roll| {
        let t = ((now - r.start) / f64::from(TICK_UP)).clamp(0.0, 1.0) as f32;
        let e = f64::from(egui::emath::easing::cubic_out(t));
        r.from + (r.target as f64 - r.from) * e
    };
    if roll.target != target {
        roll = Roll {
            from: shown_of(&roll),
            target,
            start: now,
        };
    }
    let shown = shown_of(&roll);
    ctx.data_mut(|d| d.insert_temp(key, roll));
    if now - roll.start < f64::from(TICK_UP) {
        ctx.request_repaint();
    }
    shown.round() as i64
}

/// Whether anything moves: egui's `animation_time` of 0 (tests, a reduced-motion setup) turns
/// every animation here into an instant change.
pub fn motion(ctx: &egui::Context) -> bool {
    ctx.global_style().animation_time > 0.0
}

/// [`reveal`]'s opening time (seconds, `cubic_out`: a fast start that settles).
pub const REVEAL_OPEN: f32 = 0.22;
/// [`reveal`]'s closing time (seconds, `cubic_in_out`).
pub const REVEAL_CLOSE: f32 = 0.18;

/// What [`reveal`] remembers per slot between frames.
#[derive(Clone, Copy, Debug)]
struct RevealMemo {
    /// The content's full height (the cursor advance it takes when shown in full).
    height: Option<f32>,
    /// The frame the slot was last laid out (or asked about).
    frame: u64,
}

/// An animated slot in a top-down layout: `add` laid out in full when `open` and settled
/// (exactly as if called on `ui`), nothing when closed and settled (`None`), and in between
/// clipped to `openness × full height` with the content sliding — it moves down into place
/// while opening and up out of the slot while closing, so the rows below follow smoothly.
/// Opening takes [`REVEAL_OPEN`] (`cubic_out`), closing [`REVEAL_CLOSE`] (`cubic_in_out`);
/// egui's animation requests repaints only while the value moves, so a settled slot costs
/// nothing.
///
/// A slot that was not laid out in the previous frame (first sight, a view just opened, a
/// list scrolled in from another page) shows its state at once — nothing animates on arrival.
/// So does every slot while [`motion`] is off.
pub fn reveal<R>(
    ui: &mut Ui,
    id: egui::Id,
    open: bool,
    add: impl FnOnce(&mut Ui) -> R,
) -> Option<R> {
    let ctx = ui.ctx().clone();
    let memo_id = id.with("reveal-memo");
    let frame = ctx.cumulative_frame_nr();
    let memo = ctx.data(|d| d.get_temp::<RevealMemo>(memo_id));
    let arrived = memo.is_none_or(|m| m.frame + 1 < frame);
    let time = if !motion(&ctx) || arrived {
        0.0
    } else if open {
        REVEAL_OPEN
    } else {
        REVEAL_CLOSE
    };
    let easing = if open {
        egui::emath::easing::cubic_out
    } else {
        egui::emath::easing::cubic_in_out
    };
    let t = ctx.animate_bool_with_time_and_easing(id, open, time, easing);
    let height = memo.and_then(|m| m.height);
    let save = |height: Option<f32>| {
        ctx.data_mut(|d| d.insert_temp(memo_id, RevealMemo { height, frame }));
    };
    if t <= 0.0 {
        save(height);
        return None;
    }
    if t >= 1.0 {
        let top = ui.cursor().top();
        let r = add(ui);
        save(Some(ui.cursor().top() - top));
        return Some(r);
    }
    // Part way: the slot is `t` of the last full height; the content's bottom sits on the
    // slot's bottom (so it slides), clipped to the slot. A height not measured yet (the first
    // frame of a slot never shown in full) shows nothing this frame and is measured.
    let full = height.unwrap_or(0.0);
    let shown = (t * full).round().max(0.0);
    let avail = ui.available_rect_before_wrap();
    let top = avail.top();
    let content_top = top + shown - full;
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id.with("reveal-body"))
            .max_rect(Rect::from_min_max(
                pos2(avail.left(), content_top),
                pos2(avail.right(), avail.bottom().max(content_top)),
            ))
            .layout(*ui.layout()),
    );
    let mut clip = ui.clip_rect();
    clip.min.y = clip.min.y.max(top);
    clip.max.y = clip.max.y.min(top + shown);
    child.set_clip_rect(clip);
    let r = add(&mut child);
    save(Some(child.cursor().top() - content_top));
    let used = child.min_rect();
    ui.add_space(shown);
    if shown > 0.0 {
        ui.expand_to_include_rect(Rect::from_min_max(
            pos2(used.left().max(avail.left()), top),
            pos2(used.right().min(avail.right()), top + shown),
        ));
    }
    Some(r)
}

/// Give the slot `to` the full height last measured for `from` when it has none yet, so a slot
/// opening for the first time (a row's new place) slides from its first frame.
pub fn reveal_seed_height(ctx: &egui::Context, from: egui::Id, to: egui::Id) {
    ctx.data_mut(|d| {
        let from = d.get_temp::<RevealMemo>(from.with("reveal-memo"));
        let to_id = to.with("reveal-memo");
        let has = d
            .get_temp::<RevealMemo>(to_id)
            .is_some_and(|m| m.height.is_some());
        if let Some(RevealMemo {
            height: Some(h),
            frame,
        }) = from
            && !has
        {
            let frame_to = d.get_temp::<RevealMemo>(to_id).map_or(frame, |m| m.frame);
            d.insert_temp(
                to_id,
                RevealMemo {
                    height: Some(h),
                    frame: frame_to,
                },
            );
        }
    });
}

/// Settle the slot `id` in state `open` now, with no animation (a jump that must find the
/// content laid out in full this frame, e.g. scrolling to a note's card).
pub fn reveal_snap(ctx: &egui::Context, id: egui::Id, open: bool) {
    ctx.animate_bool_with_time(id, open, 0.0);
}

/// A wrapping row inset `left` and `right` points from `ui`'s edges: widgets flow left to
/// right and wrap onto the next line at the same `left` inset (a hanging indent, unlike a
/// bare `horizontal_wrapped` with a leading `add_space`, whose second line starts at the
/// edge). A wrapping `Label` inside starts after the widget before it and continues on the
/// line below; a widget that doesn't fit after it (a chip) moves to the next line. Never
/// wider than `ui`.
pub fn inset_wrapped<R>(
    ui: &mut Ui,
    left: f32,
    right: f32,
    add: impl FnOnce(&mut Ui) -> R,
) -> egui::InnerResponse<R> {
    let max = ui.max_rect();
    let top = ui.cursor().top();
    let rect = Rect::from_min_max(
        pos2(max.left() + left, top),
        pos2((max.right() - right).max(max.left() + left + 1.0), top),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::left_to_right(egui::Align::Center).with_main_wrap(true)),
        add,
    )
}

/// `text` in `font` on one line, cut with "…" to at most `max_w` points.
pub fn truncated_galley(
    ui: &Ui,
    text: impl Into<String>,
    font: FontId,
    color: Color32,
    max_w: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.into(), font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(max_w.max(1.0));
    ui.painter().layout_job(job)
}

/// The width of a plain `egui::Button` with `text` at `size` points (its label plus the
/// button padding), for laying out a row of buttons before drawing it.
pub fn button_width(ui: &Ui, text: &str, size: f32) -> f32 {
    ui.painter()
        .layout_no_wrap(text.to_owned(), FontId::proportional(size), Color32::WHITE)
        .size()
        .x
        + 2.0 * ui.spacing().button_padding.x
}

// ---------------------------------------------------------------------------------------------
// Arrivals: things that appeared since the last frame, and how they come in.

/// Which of `ids` are new to the list `list` since its last frame: an id not laid out by
/// this list the frame before, while the list WAS laid out then (a list's first frame — a
/// view just opened, a page just loaded — reports nothing). The set laid out this frame is
/// remembered for the next.
pub fn newly_seen(ctx: &egui::Context, list: egui::Id, ids: &[i64]) -> Vec<i64> {
    let key = list.with("seen-ids");
    let frame = ctx.cumulative_frame_nr();
    let prev = ctx.data(|d| d.get_temp::<(u64, std::sync::Arc<Vec<i64>>)>(key));
    let now = std::sync::Arc::new(ids.to_vec());
    ctx.data_mut(|d| d.insert_temp(key, (frame, now)));
    match prev {
        Some((seen_frame, seen)) if seen_frame + 1 >= frame && !seen.is_empty() => ids
            .iter()
            .copied()
            .filter(|id| !seen.contains(id))
            .collect(),
        _ => Vec::new(),
    }
}

/// How long a newly born row glows (seconds).
pub const BORN_GLOW: f32 = 1.0;

/// The registry every note list shares (a note born in one list glows in all of them).
pub fn born_key() -> egui::Id {
    egui::Id::new("born-notes")
}

/// Start a born glow for `item` under `key` now (a note the brain just filed).
pub fn born(ctx: &egui::Context, key: egui::Id, item: i64) {
    if !motion(ctx) {
        return;
    }
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| d.insert_temp(key.with(("born", item)), now));
}

/// The glow left for `item` under `key`: `Some(1 → 0)` while it fades over [`BORN_GLOW`]
/// (repainting meanwhile), `None` at rest.
pub fn born_glow(ctx: &egui::Context, key: egui::Id, item: i64) -> Option<f32> {
    let id = key.with(("born", item));
    let start = ctx.data(|d| d.get_temp::<f64>(id))?;
    let now = ctx.input(|i| i.time);
    let left = 1.0 - ((now - start) / f64::from(BORN_GLOW)) as f32;
    if left <= 0.0 {
        ctx.data_mut(|d| d.remove::<f64>(id));
        return None;
    }
    ctx.request_repaint();
    Some(egui::emath::easing::cubic_out(left.clamp(0.0, 1.0)))
}

/// Seed `reveal`'s slot `id` closed, as if it had been laid out closed the frame before, so
/// the next `reveal(.., open = true)` slides it open from nothing (a row that has just been
/// born). `height` is the content's height for the first frame of the slide.
pub fn reveal_from_closed(ctx: &egui::Context, id: egui::Id, height: f32) {
    if !motion(ctx) {
        return;
    }
    let frame = ctx.cumulative_frame_nr();
    ctx.animate_bool_with_time(id, false, 0.0);
    ctx.data_mut(|d| {
        d.insert_temp(
            id.with("reveal-memo"),
            RevealMemo {
                height: Some(height),
                frame: frame.saturating_sub(1),
            },
        );
    });
}

/// How long an arriving row slides in (seconds).
pub const SLIDE_IN: f32 = 0.2;

/// Lay out `add` as an arriving row: for [`SLIDE_IN`] after `start` (egui time) its shapes
/// are faded in and slid up from 4 pt below their place (`cubic_out`). `start` `None` draws it
/// plainly. The row's layout is never moved — only its paint — so nothing below it shifts.
pub fn slide_in<R>(ui: &mut Ui, start: Option<f64>, add: impl FnOnce(&mut Ui) -> R) -> R {
    let Some(start) = start.filter(|_| motion(ui.ctx())) else {
        return add(ui);
    };
    let now = ui.input(|i| i.time);
    let t = ((now - start) / f64::from(SLIDE_IN)).clamp(0.0, 1.0) as f32;
    if t >= 1.0 {
        return add(ui);
    }
    let e = egui::emath::easing::cubic_out(t);
    let layer = ui.layer_id();
    let from = ui.painter().add(egui::Shape::Noop);
    let r = ui
        .scope(|ui| {
            ui.set_opacity(e);
            add(ui)
        })
        .inner;
    let to = ui.painter().add(egui::Shape::Noop);
    ui.ctx().graphics_mut(|g| {
        g.entry(layer).transform_range(
            from,
            to,
            egui::emath::TSTransform::from_translation(vec2(0.0, 4.0 * (1.0 - e))),
        );
    });
    ui.ctx().request_repaint();
    r
}

/// Stamp when each of `ids` arrived (egui time), for [`slide_in`]: a new entry for an id
/// not stamped yet. Stamps older than [`SLIDE_IN`] are dropped.
pub fn arrivals(ctx: &egui::Context, key: egui::Id, ids: &[i64]) {
    if !motion(ctx) {
        return;
    }
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| {
        let map = d.get_temp_mut_or_default::<std::collections::HashMap<i64, f64>>(key);
        map.retain(|_, start| now - *start < f64::from(SLIDE_IN) + 0.05);
        for id in ids {
            map.entry(*id).or_insert(now);
        }
    });
}

/// When `id` arrived, if it is still sliding in (see [`arrivals`]).
pub fn arrived_at(ctx: &egui::Context, key: egui::Id, id: i64) -> Option<f64> {
    ctx.data(|d| {
        d.get_temp::<std::collections::HashMap<i64, f64>>(key)
            .and_then(|m| m.get(&id).copied())
    })
}

/// A disclosure triangle at `center` pointing right when closed and down when open, turning
/// through 90° over [`DISCLOSURE_TURN`] when `open` changes (nothing turns on first sight).
pub const DISCLOSURE_TURN: f32 = 0.15;

pub fn disclosure(ui: &Ui, id: egui::Id, center: egui::Pos2, open: bool, color: Color32) {
    let t = if motion(ui.ctx()) {
        ui.ctx().animate_bool_with_time_and_easing(
            id.with("disclosure"),
            open,
            DISCLOSURE_TURN,
            egui::emath::easing::cubic_out,
        )
    } else if open {
        1.0
    } else {
        0.0
    };
    let angle = t * std::f32::consts::FRAC_PI_2;
    let (s, c) = angle.sin_cos();
    // the closed triangle (pointing right), rotated about its centroid
    let base = [vec2(-2.0, -3.5), vec2(-2.0, 3.5), vec2(2.5, 0.0)];
    let centroid = (base[0] + base[1] + base[2]) / 3.0;
    let pts: Vec<egui::Pos2> = base
        .iter()
        .map(|v| {
            let v = *v - centroid;
            center + vec2(v.x * c - v.y * s, v.x * s + v.y * c) + centroid
        })
        .collect();
    ui.painter()
        .add(egui::Shape::convex_polygon(pts, color, egui::Stroke::NONE));
}

/// How long a completion burst lives (seconds).
pub const CONFETTI: f32 = 0.4;

/// Six honey particles bursting from `at` over [`CONFETTI`] — for ticking the LAST open item
/// of a list. [`paint_confetti`] draws them; a burst nobody paints simply expires.
pub fn burst(ctx: &egui::Context, at: egui::Pos2) {
    if !motion(ctx) {
        return;
    }
    let now = ctx.input(|i| i.time);
    ctx.data_mut(|d| {
        let bursts = d.get_temp_mut_or_default::<Vec<(egui::Pos2, f64)>>(egui::Id::new("confetti"));
        bursts.push((at, now));
    });
    ctx.request_repaint();
}

/// Draw the live bursts over everything (a foreground layer). Call once per frame from any
/// view; costs nothing when there are none.
pub fn paint_confetti(ctx: &egui::Context, color: Color32) {
    let key = egui::Id::new("confetti");
    let Some(bursts) = ctx.data(|d| d.get_temp::<Vec<(egui::Pos2, f64)>>(key)) else {
        return;
    };
    if bursts.is_empty() {
        return;
    }
    let now = ctx.input(|i| i.time);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, key));
    let mut live = Vec::new();
    for (at, start) in bursts {
        let t = ((now - start) / f64::from(CONFETTI)) as f32;
        if t >= 1.0 {
            continue;
        }
        live.push((at, start));
        let e = egui::emath::easing::cubic_out(t);
        for i in 0..6 {
            let a = i as f32 / 6.0 * std::f32::consts::TAU - 0.4;
            let dist = 6.0 + 16.0 * e;
            let p = at + vec2(a.cos() * dist, a.sin() * dist + 10.0 * t * t);
            let r = 2.6 * (1.0 - t * 0.6);
            painter.circle_filled(p, r, color.gamma_multiply(1.0 - t));
        }
    }
    ctx.data_mut(|d| d.insert_temp(key, live));
    ctx.request_repaint();
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The box's centre and the label's cap-height centre are on the same line (±1 pt), in a
    /// top-aligned and a centre-aligned row, for the text sizes the app uses.
    #[test]
    fn the_box_is_centred_on_the_labels_cap_height() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        for size in [12.5_f32, 13.0, 15.0] {
            for centred in [false, true] {
                let mut out = None;
                let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
                    let font = FontId::proportional(size);
                    let layout = if centred {
                        egui::Layout::left_to_right(egui::Align::Center)
                    } else {
                        egui::Layout::left_to_right(egui::Align::Min)
                    };
                    ui.with_layout(layout, |ui| {
                        let mut on = true;
                        let b = check_box(ui, &mut on, &font, 1);
                        let l = ui.label(egui::RichText::new("Hello").font(font.clone()));
                        let cap = cap_center(ui, &font);
                        out = Some((b.rect.center().y, l.rect.top() + cap));
                    });
                });
                output.textures_delta.clear();
                let (bx, cap) = out.expect("laid out");
                assert!(
                    (bx - cap).abs() <= 1.0,
                    "size {size}: box {bx} vs cap {cap}"
                );
            }
        }
    }

    /// Run one frame at egui time `t` with motion on; `f` draws.
    fn frame(ctx: &egui::Context, t: f64, f: impl FnMut(&mut Ui)) -> egui::FullOutput {
        let input = egui::RawInput {
            time: Some(t),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut f = f;
        let mut out = ctx.run_ui(input, |ui| f(ui));
        out.textures_delta.clear();
        out
    }

    /// The tick pops in over a few frames after the change, then nothing repaints; a box
    /// first drawn checked doesn't animate.
    #[test]
    fn the_tick_pops_then_settles() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let font = FontId::proportional(13.0);
        let mut on = true;
        for i in 0..3 {
            frame(&ctx, f64::from(i) / 60.0, |ui| {
                check_box(ui, &mut on, &font, 1);
            });
        }
        assert!(!ctx.has_requested_repaint(), "first sight: at rest");
        // a change to checked starts the pop (as the click would: the value changes between frames)
        // unchecked: the tick fades out, then rests
        on = false;
        let mut t = 0.1;
        for _ in 0..20 {
            frame(&ctx, t, |ui| {
                check_box(ui, &mut on, &font, 1);
            });
            t += 1.0 / 60.0;
        }
        assert!(!ctx.has_requested_repaint(), "faded: at rest");
        on = true;
        let mut moving = 0;
        for _ in 0..30 {
            let out = frame(&ctx, t, |ui| {
                check_box(ui, &mut on, &font, 1);
            });
            if out.viewport_output[&egui::ViewportId::ROOT].repaint_delay
                == std::time::Duration::ZERO
            {
                moving += 1;
            }
            t += 1.0 / 60.0;
        }
        assert!((2..=12).contains(&moving), "popped over {moving} frames");
        assert!(!ctx.has_requested_repaint(), "settled: idle");
    }

    /// A reveal: nothing when closed, part of the height while moving, all of it when open
    /// (exactly the content's own advance), and idle once settled.
    #[test]
    fn a_reveal_grows_from_nothing_to_the_contents_height() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        let id = egui::Id::new("slot");
        let mut open = false;
        let mut heights = Vec::new();
        let mut t = 0.0;
        for i in 0..30 {
            if i == 2 {
                open = true;
            }
            frame(&ctx, t, |ui| {
                let top = ui.cursor().top();
                let shown = reveal(ui, id, open, |ui| {
                    for _ in 0..4 {
                        ui.label("row");
                    }
                });
                heights.push((shown.is_some(), ui.cursor().top() - top));
            });
            t += 1.0 / 60.0;
        }
        assert_eq!(heights[0], (false, 0.0), "closed: nothing");
        let full = heights.last().unwrap().1;
        assert!(full > 40.0);
        let partial = heights
            .iter()
            .filter(|(_, h)| *h > 0.0 && *h < full)
            .count();
        assert!(partial >= 3, "{heights:?}");
        assert!(
            heights.windows(2).all(|w| w[0].1 <= w[1].1),
            "grows monotonically: {heights:?}"
        );
        assert!(!ctx.has_requested_repaint(), "settled: idle");
    }
}
