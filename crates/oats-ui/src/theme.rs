//! Design tokens and the egui style install — the dark charcoal look of the SwiftInvert shell
//! (ported nearly verbatim): the chrome values are our own, in the family of the lightcraft
//! Charcoal theme, and the UI is set in the operating system's own font (SF Pro on macOS, with
//! its optical-size and grade axes tuned) so the window reads as native. Dark is the default; a
//! light set exists so a toggle has somewhere to go, but nothing persists it yet.

use egui::{Color32, CornerRadius, FontFamily, FontId, Stroke, Visuals};

/// The type scale: five sizes, nothing in between. Page titles and day headings in the
/// medium face ([`font_medium`]), the rest regular.
pub mod scale {
    /// A page's title ("Work › Export rewrite", "December 2026", "Todos").
    pub const TITLE: f32 = 20.0;
    /// A heading inside a page: day headings, "Completed (2)", a note card's title.
    pub const HEADING: f32 = 14.0;
    /// Body text: transcript lines, summaries, items, rows.
    pub const BODY: f32 = 13.0;
    /// Section labels ("Next steps", "Decisions"), chips, meta lines, the status strip.
    pub const LABEL: f32 = 11.0;
    /// The smallest: dates in rows, tags, counts.
    pub const SMALL: f32 = 10.5;
}

/// Corner radius of a note card and of every pop-up card.
pub const CARD_RADIUS: f32 = 12.0;
/// Corner radius of rows (sidebar, note rows, calendar tiles) and buttons.
pub const ROW_RADIUS: f32 = 7.0;

/// Colour and metric tokens. Fetched per frame with [`Tokens::get`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    /// Panels, menu bar, control bar.
    pub chrome: Color32,
    /// Behind the canvas when no canvas colour is chosen (never shown in practice).
    pub canvas: Color32,
    pub divider: Color32,
    pub inset: Color32,
    pub field: Color32,
    pub button: Color32,
    pub button_border: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub text: Color32,
    pub text_secondary: Color32,
    pub text_tertiary: Color32,
    pub text_disabled: Color32,
    pub track: Color32,
    pub knob: Color32,
    pub knob_border: Color32,
    pub accent: Color32,
    /// The warm "oat" colour: what is new or alive — today's notes, the most recent note, the
    /// brain at work. Never a control colour (that is `accent`).
    pub highlight: Color32,
    pub danger: Color32,
    /// Default width of the left sidebar (Views + Categories).
    pub sidebar_w: f32,
    /// The listen control bar at the top of the transcript pane.
    pub control_bar_h: f32,
    /// The inset status strip at the bottom of the transcript pane.
    pub status_h: f32,
    /// Sidebar row height.
    pub row_h: f32,
    pub menu_bar_h: f32,
    pub dark: bool,
}

impl Default for Tokens {
    fn default() -> Self {
        Self::dark()
    }
}

impl Tokens {
    /// The default dark set.
    pub fn dark() -> Self {
        let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        Tokens {
            // a warm-neutral ladder, three steps apart: the content canvas is the floor, the
            // sidebar and bars one step up, cards and fields another — depth by fill, not by
            // borders (which are now a hair above their surface)
            chrome: rgb(0x252320),
            canvas: rgb(0x1b1a18),
            divider: rgb(0x151412),
            inset: rgb(0x2d2b27),
            field: rgb(0x1f1e1b),
            button: rgb(0x34322d),
            button_border: rgb(0x3b3934),
            hover: rgb(0x3a3833),
            pressed: rgb(0x44413b),
            text: rgb(0xefebe4),
            text_secondary: rgb(0xaca69c),
            text_tertiary: rgb(0x7f7a71),
            text_disabled: rgb(0x5b5750),
            track: rgb(0x4a4741),
            knob: rgb(0xe6e1d8),
            knob_border: rgb(0x1b1a18),
            accent: rgb(0x8db4f0),
            highlight: rgb(0xe6b450),
            danger: rgb(0xe0665f),
            sidebar_w: 220.0,
            control_bar_h: 34.0,
            status_h: 18.0,
            row_h: 22.0,
            menu_bar_h: 24.0,
            dark: true,
        }
    }

    /// A light set (the toggle target; the shell does not persist a choice yet).
    pub fn light() -> Self {
        let rgb = |v: u32| Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8);
        Tokens {
            chrome: rgb(0xf3f0ea),
            canvas: rgb(0xfbf9f5),
            divider: rgb(0xe4e0d8),
            inset: rgb(0xffffff),
            field: rgb(0xffffff),
            button: rgb(0xece8e1),
            button_border: rgb(0xe0dbd2),
            hover: rgb(0xe6e2da),
            pressed: rgb(0xdad5cc),
            text: rgb(0x272420),
            text_secondary: rgb(0x625d55),
            text_tertiary: rgb(0x938d83),
            text_disabled: rgb(0xbfb9af),
            track: rgb(0xcfc9bf),
            knob: rgb(0xffffff),
            knob_border: rgb(0x9a948a),
            accent: rgb(0x3b74d4),
            highlight: rgb(0xb8831a),
            danger: rgb(0xc9423a),
            dark: false,
            ..Self::dark()
        }
    }

    /// The tokens installed on `ctx` (dark when none were installed).
    pub fn get(ctx: &egui::Context) -> Tokens {
        ctx.data(|d| d.get_temp::<Tokens>(egui::Id::NULL))
            .unwrap_or_default()
    }

    /// `accent` at `alpha` (0…1).
    pub fn accent_alpha(&self, alpha: f32) -> Color32 {
        self.accent.gamma_multiply(alpha)
    }

    /// A voice's stable colour (transcript speaker tags): the voice id hashed into six muted
    /// hues in the accent's family (the accent itself first), lighter in the dark set.
    pub fn speaker_colour(&self, id: i64) -> Color32 {
        const DARK: [u32; 6] = [0x8db4f0, 0x5fc2b2, 0xe6b450, 0xe08aa0, 0xb0a0e8, 0x9fc47a];
        const LIGHT: [u32; 6] = [0x2f74c0, 0x23867a, 0xa8742a, 0xa3506a, 0x6c58b0, 0x5a8738];
        let palette = if self.dark { DARK } else { LIGHT };
        // splitmix-style mix so neighbouring ids land on different hues
        let mut x = id as u64 ^ 0x9e37_79b9_7f4a_7c15;
        x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        x ^= x >> 31;
        let v = palette[(x % palette.len() as u64) as usize];
        Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
    }

    /// `highlight` at `alpha` (0…1).
    pub fn highlight_alpha(&self, alpha: f32) -> Color32 {
        self.highlight.gamma_multiply(alpha)
    }

    /// Primary text at `alpha`.
    pub fn text_alpha(&self, alpha: f32) -> Color32 {
        self.text.gamma_multiply(alpha)
    }

    /// The medium face at `size`.
    pub fn medium(&self, ctx: &egui::Context, size: f32) -> FontId {
        font_medium(ctx, size)
    }

    /// Body font.
    pub fn font(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Proportional)
    }

    /// Monospaced digits for value read-outs.
    pub fn mono(&self, size: f32) -> FontId {
        FontId::new(size, FontFamily::Monospace)
    }
}

/// Install the default (dark) theme on `ctx` with the BUNDLED font (Inter) — deterministic, for
/// tests and the selftest. The app itself calls [`install_with`] with [`FontChoice::System`].
pub fn install(ctx: &egui::Context) {
    install_tokens(ctx, Tokens::dark());
    let _ = install_fonts(ctx, FontChoice::Bundled);
}

/// Which typeface the UI sets in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FontChoice {
    /// The operating system's own UI font (SF Pro, the desktop's font, Segoe UI), read at
    /// runtime; Inter when it can't be loaded.
    System,
    /// Inter, bundled — the same everywhere (tests, the selftest's screenshots).
    Bundled,
}

/// The default theme with the given font; returns a description of the face in use.
pub fn install_with(ctx: &egui::Context, font: FontChoice) -> String {
    install_tokens(ctx, Tokens::dark());
    install_fonts(ctx, font)
}

/// Which token set the window uses (Preferences ▸ Appearance).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Appearance {
    /// Follow the system's dark / light setting (egui reports it per frame).
    #[default]
    System,
    Dark,
    Light,
}

impl Appearance {
    /// The token set for this choice given the system's current setting.
    pub fn tokens(self, system_dark: bool) -> Tokens {
        match self {
            Appearance::System if system_dark => Tokens::dark(),
            Appearance::System | Appearance::Light => Tokens::light(),
            Appearance::Dark => Tokens::dark(),
        }
    }
}

/// Swap the token set (keeps the fonts): `apply_appearance` once per frame is cheap — it only
/// re-installs when the set would change (`Tokens::dark` differs from what is stored).
pub fn apply_appearance(ctx: &egui::Context, appearance: Appearance) {
    let system_dark = ctx.input(|i| i.raw.system_theme) != Some(egui::Theme::Light);
    let want = appearance.tokens(system_dark);
    if Tokens::get(ctx).dark != want.dark {
        install_tokens(ctx, want);
    }
}

/// SF Pro `GRAD` axis value (400 = the font's default, 1000 = max) compensating for egui's
/// lighter rasterization.
const SYSTEM_FONT_GRADE: f32 = 600.0;

/// SF Pro `wght` for the medium family (400 regular, 510 Medium, 590 Semibold): a slight step up
/// for toggle labels and panel titles.
const SYSTEM_FONT_MEDIUM_WEIGHT: f32 = 510.0;

/// The medium-weight proportional family (see [`Tokens::font_medium`]).
pub fn medium_family() -> FontFamily {
    FontFamily::Name("medium".into())
}

/// The medium weight at `size` — the regular face where the font has no weight axis, and plain
/// proportional before the theme's fonts are installed (egui panics on an unknown family).
pub fn font_medium(ctx: &egui::Context, size: f32) -> FontId {
    let family = medium_family();
    if ctx.fonts(|f| f.definitions().families.contains_key(&family)) {
        FontId::new(size, family)
    } else {
        FontId::proportional(size)
    }
}

/// Inter Regular (SIL OFL 1.1, `assets/fonts/`): the fallback UI font.
const INTER: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");

/// The proportional family, in priority order: the system UI font (when chosen and found), then
/// bundled Inter, then egui's own faces (Ubuntu Light, Noto Emoji, its emoji/icon font), then
/// Hack at the very end — it carries the plain symbols the UI draws (`↶ ↷ ▸ ⇧`, geometric
/// shapes) that the text faces lack, so they don't render as boxes. Monospace is untouched.
fn install_fonts(ctx: &egui::Context, choice: FontChoice) -> String {
    let mut fonts = egui::FontDefinitions::default();
    let mut front: Vec<String> = Vec::new();
    let mut medium_front: Vec<String> = Vec::new();
    let mut description = "Inter (bundled)".to_owned();
    if choice == FontChoice::System
        && let Some(sys) = crate::system_font::discover()
    {
        let mut data = egui::FontData {
            font: std::borrow::Cow::Owned(sys.bytes),
            index: sys.index,
            tweak: Default::default(),
        };
        // SF Pro is a variable font with an optical-size axis: pin it to text size so UI labels
        // get the "SF Text" letterforms AppKit uses at these sizes.
        let opsz = data
            .variation_axes()
            .into_iter()
            .find(|a| a.tag == egui::epaint::text::Tag::new(b"opsz"))
            .map(|a| 13.0f32.clamp(a.range.min, a.range.max));
        if let Some(v) = opsz {
            data.tweak.coords.push(b"opsz", v);
        }
        // egui rasterizes without CoreText's stem darkening, so the same face reads visibly
        // lighter than in an AppKit app. SF Pro's grade axis thickens strokes WITHOUT changing
        // advance widths (unlike `wght`), so layout is untouched. OATS_FONT_GRADE
        // overrides for tuning.
        let grade = std::env::var("OATS_FONT_GRADE")
            .ok()
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(SYSTEM_FONT_GRADE);
        if let Some(axis) = data
            .variation_axes()
            .into_iter()
            .find(|a| a.tag == egui::epaint::text::Tag::new(b"GRAD"))
        {
            data.tweak
                .coords
                .push(b"GRAD", grade.clamp(axis.range.min, axis.range.max));
        }
        // The medium face: the same font with its weight axis raised (egui has no bold —
        // `RichText::strong` only changes colour).
        if data
            .variation_axes()
            .into_iter()
            .any(|a| a.tag == egui::epaint::text::Tag::new(b"wght"))
        {
            let mut medium = data.clone();
            medium.tweak.coords.push(b"wght", SYSTEM_FONT_MEDIUM_WEIGHT);
            fonts
                .font_data
                .insert("system-ui-medium".to_owned(), std::sync::Arc::new(medium));
            medium_front.push("system-ui-medium".to_owned());
        }
        fonts
            .font_data
            .insert("system-ui".to_owned(), std::sync::Arc::new(data));
        front.push("system-ui".to_owned());
        description = sys.description;
    }
    fonts.font_data.insert(
        "Inter".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(INTER)),
    );
    front.push("Inter".to_owned());
    let hack = fonts
        .families
        .get(&FontFamily::Monospace)
        .and_then(|f| f.first())
        .cloned();
    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        for (i, name) in front.into_iter().enumerate() {
            prop.insert(i, name);
        }
        if let Some(hack) = hack
            && !prop.contains(&hack)
        {
            prop.push(hack);
        }
    }
    // The medium family always exists (an unknown family panics in egui): the medium face when
    // there is one, then the whole proportional chain.
    let mut medium_chain = medium_front;
    if let Some(prop) = fonts.families.get(&FontFamily::Proportional) {
        medium_chain.extend(prop.iter().cloned());
    }
    fonts.families.insert(medium_family(), medium_chain);
    ctx.set_fonts(fonts);
    description
}

/// Install `t` as the active theme: visuals for BOTH egui themes so a system light/dark follow
/// can never swap in egui's stock look, plus spacing and text styles.
pub fn install_tokens(ctx: &egui::Context, t: Tokens) {
    ctx.options_mut(|o| {
        // ⌘+ / ⌘- must never resize egui itself.
        o.zoom_with_keyboard = false;
        // A wheel notch scrolls the transcript a comfortable distance.
        o.input_options.line_scroll_speed = 60.0;
        // eframe persists egui's `Options` with the rest of its memory, and these debug
        // switches ride along: one debug launch saved `warn_on_id_clash: true`, and every
        // release build after it drew the red "Double use of widget ID" overlay. Pin them to
        // this build (`install_tokens` runs in the creator, after the memory is loaded).
        o.warn_on_id_clash = cfg!(debug_assertions);
        o.tessellation_options.debug_paint_clip_rects = false;
        o.tessellation_options.debug_paint_text_rects = false;
        o.tessellation_options.debug_ignore_clip_rects = false;
    });
    ctx.data_mut(|d| d.insert_temp(egui::Id::NULL, t));
    let mut v = if t.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    v.panel_fill = t.chrome;
    v.window_fill = t.chrome;
    v.extreme_bg_color = t.field;
    v.faint_bg_color = t.inset;
    v.window_stroke = Stroke::new(1.0, t.button_border);
    v.window_corner_radius = CornerRadius::same(CARD_RADIUS as u8);
    v.menu_corner_radius = CornerRadius::same(8);
    v.selection.bg_fill = t.accent.gamma_multiply(0.4);
    v.selection.stroke = Stroke::new(1.0, t.accent);
    v.override_text_color = Some(t.text);
    v.hyperlink_color = t.accent;
    v.popup_shadow = egui::epaint::Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_black_alpha(if t.dark { 140 } else { 50 }),
    };
    v.window_shadow = v.popup_shadow;
    let w = &mut v.widgets;
    craft_ui::theme::WidgetPalette {
        noninteractive: t.chrome,
        inactive: t.button,
        hovered: t.hover,
        active: t.pressed,
        open: t.hover,
    }
    .apply_to(
        w,
        CornerRadius::same(ROW_RADIUS as u8),
        Stroke::new(1.0, t.text),
    );
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.divider);
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.text_secondary);
    w.inactive.bg_stroke = Stroke::new(1.0, t.button_border);
    w.inactive.fg_stroke = Stroke::new(1.0, t.text);
    w.hovered.bg_stroke = Stroke::new(1.0, t.button_border);
    w.active.bg_stroke = Stroke::new(1.0, t.accent);
    ctx.set_visuals_of(egui::Theme::Dark, v.clone());
    ctx.set_visuals_of(egui::Theme::Light, v);
    ctx.set_theme(if t.dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 5.0);
        s.spacing.button_padding = egui::vec2(10.0, 4.0);
        s.spacing.interact_size.y = 20.0;
        s.spacing.menu_margin = egui::Margin::same(6);
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(scale::BODY));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(scale::BODY));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(scale::SMALL));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(11.5));
        s.text_styles
            .insert(egui::TextStyle::Heading, FontId::proportional(scale::TITLE));
        s.animation_time = 0.12;
        // Tooltips: a slightly longer hover before one appears, and NO grace period — moving to
        // another element hides the tooltip and starts the delay over (egui's default shows the
        // next tooltip at once within 0.2 s, which reads as a flicker across a row of icons).
        s.interaction.tooltip_delay = 0.8;
        s.interaction.tooltip_grace_time = 0.0;
    });
}

/// sRGB float triple → `Color32`.
pub fn rgb_f(c: [f32; 3]) -> Color32 {
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
    Color32::from_rgb(q(c[0]), q(c[1]), q(c[2]))
}

/// `Color(white: w)`.
pub fn gray_f(w: f32) -> Color32 {
    rgb_f([w, w, w])
}
