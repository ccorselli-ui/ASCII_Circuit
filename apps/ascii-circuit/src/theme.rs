//! Design tokens (colours, corners, fonts) in the style of a modern dark CAD tool,
//! plus a light variant.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Shadow, Stroke, TextStyle};
use std::sync::Arc;

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub dark: bool,
    /// Page background, behind everything.
    pub bg: Color32,
    /// Side panels and bars.
    pub panel: Color32,
    /// Cards and tiles.
    pub card: Color32,
    /// Inputs, hovered tiles.
    pub raised: Color32,
    /// The drawing area.
    pub canvas: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub accent_soft: Color32,
    pub link: Color32,
    pub warm: Color32,
    pub warm_soft: Color32,
    pub gold: Color32,
    pub grid_dot: Color32,
    pub grid_major: Color32,
    pub ink: Color32,
}

pub const R_CARD: u8 = 14;
pub const R_BUTTON: u8 = 10;
pub const R_SMALL: u8 = 7;

const fn hex(rgb: u32) -> Color32 {
    Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

impl Theme {
    pub const DARK: Theme = Theme {
        dark: true,
        bg: hex(0x06080d),
        panel: hex(0x0a0d14),
        card: hex(0x0f131c),
        raised: hex(0x151a25),
        canvas: hex(0x080b11),
        border: Color32::from_rgba_premultiplied(14, 14, 15, 14),
        border_strong: hex(0x1f2633),
        text: hex(0xf1f4fa),
        text2: hex(0xb9c2d3),
        muted: hex(0x8791a5),
        accent: hex(0x2f7de8),
        accent_hover: hex(0x4a8ff0),
        accent_soft: Color32::from_rgba_premultiplied(11, 18, 26, 26),
        link: hex(0x8cc4ff),
        warm: hex(0xf0bd88),
        warm_soft: Color32::from_rgba_premultiplied(21, 15, 9, 23),
        gold: hex(0xe8c16a),
        grid_dot: hex(0x1a2030),
        grid_major: hex(0x232b3d),
        ink: hex(0xe6ebf5),
    };

    pub const LIGHT: Theme = Theme {
        dark: false,
        bg: hex(0xeef1f6),
        panel: hex(0xf7f8fb),
        card: hex(0xffffff),
        raised: hex(0xeef1f6),
        canvas: hex(0xffffff),
        border: hex(0xe1e5ec),
        border_strong: hex(0xd3d9e3),
        text: hex(0x121722),
        text2: hex(0x3b4456),
        muted: hex(0x6b7488),
        accent: hex(0x2f7de8),
        accent_hover: hex(0x1f6ad6),
        accent_soft: Color32::from_rgba_premultiplied(7, 19, 36, 24),
        link: hex(0x1f6ad6),
        warm: hex(0xc0692a),
        warm_soft: Color32::from_rgba_premultiplied(30, 16, 6, 20),
        gold: hex(0xb8860b),
        grid_dot: hex(0xdfe4ec),
        grid_major: hex(0xc9d0dc),
        ink: hex(0x121722),
    };

    pub fn get(dark: bool) -> Theme {
        if dark {
            Theme::DARK
        } else {
            Theme::LIGHT
        }
    }

    /// Hairline around cards: a little lighter than the panel in dark mode.
    pub fn hairline(&self) -> Stroke {
        if self.dark {
            Stroke::new(1.0, hex(0x1a2030))
        } else {
            Stroke::new(1.0, self.border)
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut visuals = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        visuals.panel_fill = self.panel;
        visuals.window_fill = self.card;
        visuals.extreme_bg_color = self.raised;
        visuals.faint_bg_color = self.card;
        visuals.code_bg_color = self.raised;
        visuals.hyperlink_color = self.link;
        visuals.selection.bg_fill = self.accent.gamma_multiply(0.35);
        visuals.selection.stroke = Stroke::new(1.0, self.accent);
        visuals.window_corner_radius = CornerRadius::same(R_CARD);
        visuals.menu_corner_radius = CornerRadius::same(R_BUTTON);
        visuals.window_stroke = self.hairline();
        visuals.window_shadow = Shadow { offset: [0, 18], blur: 40, spread: 0, color: Color32::from_black_alpha(if self.dark { 150 } else { 40 }) };
        visuals.popup_shadow = Shadow { offset: [0, 10], blur: 28, spread: 0, color: Color32::from_black_alpha(if self.dark { 140 } else { 36 }) };
        visuals.override_text_color = None;
        visuals.indent_has_left_vline = false;

        let w = &mut visuals.widgets;
        let r = CornerRadius::same(R_BUTTON);
        w.noninteractive.bg_fill = self.card;
        w.noninteractive.weak_bg_fill = self.card;
        w.noninteractive.bg_stroke = self.hairline();
        w.noninteractive.fg_stroke = Stroke::new(1.0, self.text2);
        w.noninteractive.corner_radius = r;

        w.inactive.bg_fill = self.raised;
        w.inactive.weak_bg_fill = self.raised;
        w.inactive.bg_stroke = Stroke::new(1.0, self.border_strong);
        w.inactive.fg_stroke = Stroke::new(1.0, self.text2);
        w.inactive.corner_radius = r;

        w.hovered.bg_fill = if self.dark { hex(0x1b2130) } else { hex(0xe6eaf1) };
        w.hovered.weak_bg_fill = w.hovered.bg_fill;
        w.hovered.bg_stroke = Stroke::new(1.0, self.accent.gamma_multiply(0.6));
        w.hovered.fg_stroke = Stroke::new(1.0, self.text);
        w.hovered.corner_radius = r;
        w.hovered.expansion = 0.0;

        w.active.bg_fill = self.accent;
        w.active.weak_bg_fill = self.accent;
        w.active.bg_stroke = Stroke::new(1.0, self.accent);
        w.active.fg_stroke = Stroke::new(1.0, Color32::WHITE);
        w.active.corner_radius = r;
        w.active.expansion = 0.0;

        w.open.bg_fill = self.raised;
        w.open.weak_bg_fill = self.raised;
        w.open.bg_stroke = Stroke::new(1.0, self.accent.gamma_multiply(0.6));
        w.open.fg_stroke = Stroke::new(1.0, self.text);
        w.open.corner_radius = r;

        ctx.set_visuals(visuals);

        ctx.all_styles_mut(|style| {
            style.spacing.item_spacing = egui::vec2(8.0, 8.0);
            style.spacing.button_padding = egui::vec2(12.0, 6.0);
            style.spacing.interact_size.y = 30.0;
            style.spacing.menu_margin = Margin::same(8);
            style.spacing.window_margin = Margin::same(16);
            style.spacing.indent = 14.0;
            style.text_styles = [
                (TextStyle::Heading, FontId::new(18.0, FontFamily::Name("heading".into()))),
                (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
                (TextStyle::Button, FontId::new(13.5, FontFamily::Proportional)),
                (TextStyle::Small, FontId::new(12.0, FontFamily::Proportional)),
                (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
            ]
            .into();
        });
    }
}

/// Inter for the interface, Sora (semi-bold) for headings, JetBrains Mono for the drawing.
/// egui's own fonts stay behind them for symbols and other scripts.
pub fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let add = |fonts: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    };
    add(&mut fonts, "inter", include_bytes!("../../../assets/fonts/Inter-Regular.ttf"));
    add(&mut fonts, "inter-semibold", include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf"));
    add(&mut fonts, "sora", include_bytes!("../../../assets/fonts/Sora-SemiBold.ttf"));
    add(&mut fonts, "jetbrains", include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf"));

    let fallback_prop = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let fallback_mono = fonts.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();

    let mut prop = vec!["inter".to_owned()];
    prop.extend(fallback_prop.iter().cloned());
    prop.extend(fallback_mono.iter().cloned());
    fonts.families.insert(FontFamily::Proportional, prop);

    let mut strong = vec!["inter-semibold".to_owned()];
    strong.extend(fallback_prop.iter().cloned());
    strong.extend(fallback_mono.iter().cloned());
    fonts.families.insert(FontFamily::Name("strong".into()), strong);

    let mut heading = vec!["sora".to_owned(), "inter-semibold".to_owned()];
    heading.extend(fallback_prop.iter().cloned());
    heading.extend(fallback_mono.iter().cloned());
    fonts.families.insert(FontFamily::Name("heading".into()), heading);

    let mut mono = vec!["jetbrains".to_owned()];
    mono.extend(fallback_mono.iter().cloned());
    fonts.families.insert(FontFamily::Monospace, mono);

    ctx.set_fonts(fonts);
}

pub fn heading_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("heading".into()))
}

pub fn strong_font(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("strong".into()))
}
