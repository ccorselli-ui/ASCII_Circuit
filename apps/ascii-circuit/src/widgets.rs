//! Small styled building blocks: cards, buttons, tiles, icons.

use crate::grid::Art;
use crate::i18n::tr;
use crate::symbols::Symbol;
use crate::theme::{heading_font, strong_font, Theme, R_BUTTON, R_CARD, R_SMALL};
use egui::{pos2, vec2, Align2, Color32, CornerRadius, FontId, Margin, Painter, Pos2, Rect, Response, RichText, Sense, Shadow, Shape, Stroke, StrokeKind, Ui, Vec2};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolIcon {
    Select,
    Component,
    Wire,
    Line,
    Box,
    Text,
    Pen,
    Eraser,
}

pub fn section_label(ui: &mut Ui, t: &Theme, text: &str) {
    ui.label(RichText::new(text).font(strong_font(11.0)).color(t.link).extra_letter_spacing(1.2));
}

pub fn option_label(ui: &mut Ui, t: &Theme, text: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(text).color(t.muted).size(12.0));
}

pub fn card_title(ui: &mut Ui, t: &Theme, text: &str) {
    ui.label(RichText::new(text).font(heading_font(14.5)).color(t.text));
    ui.add_space(2.0);
}

pub fn card(ui: &mut Ui, t: &Theme, add: impl FnOnce(&mut Ui)) {
    egui::Frame::new()
        .fill(t.card)
        .stroke(t.hairline())
        .corner_radius(CornerRadius::same(R_CARD))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui);
        });
}

pub fn pill(ui: &mut Ui, t: &Theme, text: &str) {
    let galley = ui.painter().layout_no_wrap(text.to_string(), FontId::proportional(11.0), t.link);
    let size = galley.size() + vec2(16.0, 6.0);
    let (rect, _) = ui.allocate_exact_size(size, Sense::hover());
    let stroke = Stroke::new(1.0, if t.dark { Color32::from_rgb(0x1f, 0x2a, 0x3d) } else { t.border });
    ui.painter().rect(rect, CornerRadius::same(255), t.accent_soft, stroke, StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, t.link);
}

pub fn kbd(ui: &mut Ui, t: &Theme, text: &str) {
    egui::Frame::new()
        .fill(t.raised)
        .stroke(Stroke::new(1.0, t.border_strong))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(Margin::symmetric(6, 1))
        .show(ui, |ui| {
            ui.label(RichText::new(text).monospace().size(11.0).color(t.text2));
        });
}

/// The blue call-to-action button with a soft glow.
pub fn primary_button(ui: &mut Ui, t: &Theme, text: &str) -> Response {
    let glow_idx = ui.painter().add(Shape::Noop);
    let resp = ui.add(
        egui::Button::new(RichText::new(text).font(strong_font(13.5)).color(Color32::WHITE))
            .fill(t.accent)
            .stroke(Stroke::new(1.0, t.accent_hover))
            .corner_radius(CornerRadius::same(R_BUTTON))
            .min_size(vec2(0.0, 34.0)),
    );
    let glow = Shadow { offset: [0, 8], blur: 22, spread: 0, color: t.accent.gamma_multiply(if resp.hovered() { 0.55 } else { 0.35 }) };
    ui.painter().set(glow_idx, glow.as_shape(resp.rect.shrink2(vec2(8.0, 4.0)), CornerRadius::same(R_BUTTON)));
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn secondary_button(ui: &mut Ui, t: &Theme, text: &str) -> Response {
    ui.add(
        egui::Button::new(RichText::new(text).font(strong_font(13.5)).color(t.text))
            .fill(t.raised)
            .stroke(Stroke::new(1.0, t.border_strong))
            .corner_radius(CornerRadius::same(R_BUTTON))
            .min_size(vec2(0.0, 34.0)),
    )
}

/// A row of options where exactly one is chosen.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, t: &Theme, value: &mut T, options: &[(T, &str)]) {
    egui::Frame::new().fill(t.raised).corner_radius(CornerRadius::same(R_BUTTON)).inner_margin(Margin::same(3)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let n = options.len() as f32;
            let w = ((ui.available_width() - 3.0 * (n - 1.0)) / n).floor();
            for (v, label) in options {
                let selected = *value == *v;
                let b = egui::Button::new(RichText::new(*label).size(12.5).color(if selected { Color32::WHITE } else { t.text2 }))
                    .fill(if selected { t.accent } else { Color32::TRANSPARENT })
                    .stroke(Stroke::NONE)
                    .corner_radius(CornerRadius::same(R_SMALL))
                    .min_size(vec2(w, 26.0));
                if ui.add(b).clicked() {
                    *value = *v;
                }
            }
        });
    });
}

pub fn search_field(ui: &mut Ui, t: &Theme, text: &mut String) {
    egui::Frame::new()
        .fill(t.raised)
        .stroke(Stroke::new(1.0, t.border_strong))
        .corner_radius(CornerRadius::same(R_BUTTON))
        .inner_margin(Margin::symmetric(10, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                let p = ui.painter();
                p.circle_stroke(r.center() - vec2(1.5, 1.5), 4.5, Stroke::new(1.5, t.muted));
                p.line_segment([r.center() + vec2(2.0, 2.0), r.center() + vec2(6.0, 6.0)], Stroke::new(1.5, t.muted));
                ui.add(egui::TextEdit::singleline(text).hint_text(tr("Bauteil suchen …", "Search components …")).frame(egui::Frame::NONE).desired_width(f32::INFINITY));
            });
        });
}

fn tile_colors(t: &Theme, selected: bool, hovered: bool) -> (Color32, Stroke) {
    if selected {
        (t.accent_soft, Stroke::new(1.0, t.accent))
    } else if hovered {
        (t.raised, Stroke::new(1.0, t.border_strong))
    } else {
        (t.card, t.hairline())
    }
}

pub fn tool_tile(ui: &mut Ui, t: &Theme, icon: ToolIcon, label: &str, selected: bool, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let (fill, stroke) = tile_colors(t, selected, resp.hovered());
    p.rect(rect, CornerRadius::same(R_BUTTON), fill, stroke, StrokeKind::Inside);
    let icon_rect = Rect::from_center_size(pos2(rect.center().x, rect.min.y + 21.0), vec2(18.0, 18.0));
    paint_tool_icon(p, icon_rect, icon, if selected { t.link } else { t.text2 });
    p.text(pos2(rect.center().x, rect.max.y - 13.0), Align2::CENTER_CENTER, label, FontId::proportional(11.0), if selected { t.text } else { t.muted });
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn symbol_tile(ui: &mut Ui, t: &Theme, sym: &Symbol, selected: bool, size: Vec2) -> Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let (fill, stroke) = tile_colors(t, selected, resp.hovered());
    p.rect(rect, CornerRadius::same(R_BUTTON), fill, stroke, StrokeKind::Inside);
    let art_rect = Rect::from_min_max(rect.min + vec2(8.0, 8.0), pos2(rect.max.x - 8.0, rect.max.y - 26.0));
    let art = &sym.variants[sym.default_dir % 4];
    paint_art(p, art, art_rect, if selected { t.warm } else { t.ink }, 11.0);
    let name = sym.name().to_string();
    let color = if selected { t.text } else { t.text2 };
    let mut job = egui::text::LayoutJob::simple_singleline(name.clone(), FontId::proportional(11.0), color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width() - 12.0);
    let g = p.layout_job(job);
    p.galley(pos2(rect.center().x - g.size().x / 2.0, rect.max.y - 20.0), g, color);
    resp.on_hover_text(name).on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Draws a block of characters centred inside `rect`, as large as fits (at most `max_fs`).
pub fn paint_art(p: &Painter, art: &Art, rect: Rect, color: Color32, max_fs: f32) {
    let fs = max_fs.min(rect.width() / (art.w as f32 * 0.6)).min(rect.height() / (art.h as f32 * 1.25)).max(4.0);
    let fs = (fs * 2.0).floor() / 2.0;
    let cw = fs * 0.6;
    let ch = fs * 1.25;
    let size = vec2(cw * art.w as f32, ch * art.h as f32);
    let origin = rect.center() - size / 2.0;
    let font = FontId::monospace(fs);
    for y in 0..art.h {
        for x in 0..art.w {
            let c = art.get(x, y);
            if c != ' ' {
                p.text(origin + vec2((x as f32 + 0.5) * cw, (y as f32 + 0.5) * ch), Align2::CENTER_CENTER, c, font.clone(), color);
            }
        }
    }
}

#[derive(Clone, Copy)]
pub enum Icon {
    Undo,
    Redo,
    Sun,
    Moon,
    Sidebar,
    Panel,
}

pub fn icon_button(ui: &mut Ui, t: &Theme, icon: Icon, tip: &str, active: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    let p = ui.painter();
    let fill = if active {
        t.accent_soft
    } else if resp.hovered() {
        t.raised
    } else {
        Color32::TRANSPARENT
    };
    let stroke = if resp.hovered() || active { Stroke::new(1.0, t.border_strong) } else { Stroke::NONE };
    p.rect(rect, CornerRadius::same(R_BUTTON), fill, stroke, StrokeKind::Inside);
    let c = if active {
        t.link
    } else if resp.hovered() {
        t.text
    } else {
        t.text2
    };
    let s = Stroke::new(1.5, c);
    let r = rect.shrink(9.0);
    match icon {
        Icon::Undo | Icon::Redo => {
            // A half circle with an arrow head at its start.
            let flip = if matches!(icon, Icon::Redo) { -1.0 } else { 1.0 };
            let center = r.center() + vec2(0.0, 1.5);
            let m = |v: Vec2| -> Pos2 { pos2(center.x + flip * v.x, center.y + v.y) };
            let pts: Vec<Pos2> = (0..=12)
                .map(|i| {
                    let a = std::f32::consts::PI * (i as f32 / 12.0);
                    m(vec2(-a.cos() * 5.5, -a.sin() * 5.5))
                })
                .collect();
            p.add(Shape::line(pts, s));
            let tip_pt = m(vec2(-5.5, 0.0));
            p.line_segment([tip_pt, m(vec2(-8.5, -3.0))], s);
            p.line_segment([tip_pt, m(vec2(-2.5, -3.0))], s);
        }
        Icon::Sun => {
            p.circle_stroke(r.center(), 3.5, s);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::TAU / 8.0;
                let d = vec2(a.cos(), a.sin());
                p.line_segment([r.center() + d * 5.5, r.center() + d * 7.5], s);
            }
        }
        Icon::Moon => {
            p.circle_filled(r.center(), 6.0, c);
            let bg = if active {
                t.accent_soft
            } else if resp.hovered() {
                t.raised
            } else {
                t.panel
            };
            p.circle_filled(r.center() + vec2(3.0, -2.5), 5.2, bg);
        }
        Icon::Sidebar => {
            p.rect_stroke(r, CornerRadius::same(3), s, StrokeKind::Inside);
            p.line_segment([pos2(r.max.x - 5.0, r.min.y), pos2(r.max.x - 5.0, r.max.y)], s);
        }
        Icon::Panel => {
            p.rect_stroke(r, CornerRadius::same(3), s, StrokeKind::Inside);
            p.line_segment([pos2(r.min.x + 5.0, r.min.y), pos2(r.min.x + 5.0, r.max.y)], s);
        }
    }
    resp.on_hover_text(tip.to_string()).on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn paint_resistor_icon(p: &Painter, r: Rect, color: Color32, width: f32) {
    let s = Stroke::new(width, color);
    let y = r.center().y;
    let x0 = r.min.x;
    let w = r.width();
    let h = (w * 0.22).min(r.height() / 2.0);
    let zig = vec![
        pos2(x0, y),
        pos2(x0 + w * 0.2, y),
        pos2(x0 + w * 0.3, y - h),
        pos2(x0 + w * 0.43, y + h),
        pos2(x0 + w * 0.57, y - h),
        pos2(x0 + w * 0.7, y + h),
        pos2(x0 + w * 0.8, y),
        pos2(r.max.x, y),
    ];
    p.add(Shape::line(zig, s));
}

pub fn paint_tool_icon(p: &Painter, r: Rect, tool: ToolIcon, color: Color32) {
    let s = Stroke::new(1.5, color);
    match tool {
        ToolIcon::Select => {
            let pts = [r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()];
            for w in pts.windows(2) {
                p.extend(Shape::dashed_line(&[w[0], w[1]], s, 3.0, 2.5));
            }
            p.rect_filled(Rect::from_center_size(r.right_bottom(), vec2(4.0, 4.0)), CornerRadius::same(1), color);
        }
        ToolIcon::Component => paint_resistor_icon(p, r, color, 1.5),
        ToolIcon::Wire => {
            let a = r.left_top() + vec2(1.0, 3.0);
            let b = r.right_bottom() - vec2(3.0, 1.0);
            p.add(Shape::line(vec![a, pos2(b.x, a.y), b], s));
            p.circle_filled(a, 2.2, color);
            p.circle_filled(b, 2.2, color);
        }
        ToolIcon::Line => {
            p.line_segment([r.left_bottom() + vec2(1.0, -1.0), r.right_top() + vec2(-1.0, 1.0)], s);
        }
        ToolIcon::Box => {
            p.rect_stroke(r.shrink(1.0), CornerRadius::same(3), s, StrokeKind::Inside);
        }
        ToolIcon::Text => {
            p.text(r.center(), Align2::CENTER_CENTER, "T", heading_font(r.height() * 1.05), color);
        }
        ToolIcon::Pen => {
            p.text(r.center() + vec2(0.0, -1.0), Align2::CENTER_CENTER, "A", FontId::monospace(r.height()), color);
            p.line_segment([r.left_bottom() + vec2(2.0, 1.0), r.right_bottom() + vec2(-2.0, 1.0)], s);
        }
        ToolIcon::Eraser => {
            let c = r.center();
            let pts = vec![c + vec2(-8.0, 2.0), c + vec2(-1.0, -6.0), c + vec2(7.0, 1.0), c + vec2(1.0, 8.0), c + vec2(-3.0, 8.0)];
            p.add(Shape::closed_line(pts, s));
            p.line_segment([c + vec2(-4.5, -2.0), c + vec2(3.0, 5.0)], s);
        }
    }
}
