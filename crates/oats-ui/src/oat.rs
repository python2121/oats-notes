//! The oat: the app's character — a rounded oat grain in the honey `highlight` colour, two
//! eyes and the waveform as its voice. One painter, one set of proportions, drawn at 18 pt in
//! the sidebar header ([`mark`]) and at 40 pt in the empty states ([`empty_state`]).
//! `scripts/generate_icon.swift` draws the app icon from the same four bar heights
//! ([`BARS`]); keep the two in step when changing them.

use egui::{Color32, Pos2, Response, Sense, Stroke, Ui, pos2, vec2};

use crate::theme::Tokens;

/// The waveform's four bar heights as fractions of the oat's height (left to right).
pub const BARS: [f32; 4] = [0.20, 0.38, 0.50, 0.28];
/// Width / height of the grain.
pub const ASPECT: f32 = 0.74;
/// The grain's tilt (radians, anticlockwise): it leans back a little, listening.
pub const TILT: f32 = -0.22;
/// The eyes: their horizontal offset and height, as fractions of the oat's height.
const EYE_X: f32 = 0.13;
const EYE_Y: f32 = -0.17;
const EYE_R: f32 = 0.045;
/// The waveform's centre line, as a fraction of the height (below the middle).
const VOICE_Y: f32 = 0.18;

/// Paint the oat with its centre at `center`, `height` points tall, in `fill` with the eyes
/// and the voice in `ink`.
pub fn paint(p: &egui::Painter, center: Pos2, height: f32, fill: Color32, ink: Color32) {
    let (s, c) = TILT.sin_cos();
    let at = |x: f32, y: f32| pos2(center.x + x * c - y * s, center.y + x * s + y * c);
    let rx = height * ASPECT / 2.0;
    let ry = height / 2.0;
    let n = 40;
    let pts: Vec<Pos2> = (0..n)
        .map(|i| {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            // a grain, not an egg: the ends are pinched a touch (a cosine blend narrows the
            // waist less than the tips)
            let pinch = 1.0 - 0.08 * (2.0 * a).cos().max(0.0);
            at(rx * a.cos() * pinch, ry * a.sin())
        })
        .collect();
    p.add(egui::Shape::convex_polygon(pts, fill, Stroke::NONE));
    let r = (height * EYE_R).max(0.8);
    p.circle_filled(at(-height * EYE_X, height * EYE_Y), r, ink);
    p.circle_filled(at(height * EYE_X, height * EYE_Y), r, ink);
    let bar_w = (height * 0.075).max(1.0);
    let gap = height * 0.09;
    let x0 = -1.5 * (bar_w + gap);
    for (i, h) in BARS.iter().enumerate() {
        let x = x0 + i as f32 * (bar_w + gap);
        let h = h * height / 2.0;
        p.line_segment(
            [
                at(x, height * VOICE_Y - h / 2.0),
                at(x, height * VOICE_Y + h / 2.0),
            ],
            Stroke::new(bar_w, ink),
        );
    }
}

/// The ink the eyes and the voice are drawn in on the honey fill.
pub fn ink(t: &Tokens) -> Color32 {
    if t.dark {
        t.canvas
    } else {
        Color32::from_rgb(0x3a, 0x2a, 0x08)
    }
}

/// The oat as an inline widget `height` tall (its slot is a square).
pub fn mark(ui: &mut Ui, t: &Tokens, height: f32) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(height, height), Sense::hover());
    if ui.is_rect_visible(rect) {
        paint(ui.painter(), rect.center(), height, t.highlight, ink(t));
    }
    resp
}

/// An empty state: the oat (40 pt, a little muted), a sentence in the secondary colour and,
/// when given, one action as a link. `Some(true)` when the action was clicked.
pub fn empty_state(ui: &mut Ui, t: &Tokens, sentence: &str, action: Option<&str>) -> bool {
    let mut clicked = false;
    ui.add_space(18.0);
    ui.horizontal_top(|ui| {
        ui.add_space(14.0);
        let (rect, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
        if ui.is_rect_visible(rect) {
            paint(
                ui.painter(),
                rect.center(),
                38.0,
                t.highlight_alpha(0.85),
                ink(t),
            );
        }
        ui.add_space(6.0);
        ui.vertical(|ui| {
            ui.add_space(4.0);
            ui.set_max_width((ui.available_width() - 14.0).max(80.0));
            ui.add(
                egui::Label::new(
                    egui::RichText::new(sentence)
                        .size(crate::theme::scale::BODY)
                        .color(t.text_secondary),
                )
                .wrap(),
            );
            if let Some(action) = action {
                ui.add_space(2.0);
                let r = ui.add(
                    egui::Label::new(
                        egui::RichText::new(action)
                            .size(crate::theme::scale::BODY)
                            .color(t.accent),
                    )
                    .sense(Sense::click()),
                );
                clicked = r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked();
            }
        });
    });
    ui.add_space(18.0);
    clicked
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The grain stays inside its slot at every size the app draws it (18 pt and 40 pt).
    #[test]
    fn the_oat_fits_its_slot() {
        let ctx = egui::Context::default();
        crate::theme::install(&ctx);
        for h in [18.0_f32, 40.0] {
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let t = Tokens::get(ui.ctx());
                let slot = egui::Rect::from_center_size(pos2(100.0, 100.0), vec2(h, h));
                paint(ui.painter(), slot.center(), h, t.highlight, ink(&t));
                let shapes = ui.ctx().graphics(|g| {
                    g.get(ui.layer_id())
                        .map(|l| l.all_entries().map(|e| e.shape.clone()).collect::<Vec<_>>())
                        .unwrap_or_default()
                });
                for s in shapes {
                    let b = s.visual_bounding_rect();
                    assert!(
                        slot.expand(1.0).contains_rect(b),
                        "{h} pt: {b:?} outside {slot:?}"
                    );
                }
            });
            out.textures_delta.clear();
        }
    }
}
