//! The interface: top bar, side panels, drawing area, status bar and dialogs.

use crate::app::{Action, AsciiCircuitApp, Drag, Modal, SymRef, Tool};
use crate::draw::{CornerStyle, CrossStyle};
use crate::grid::{Art, CellRect};
use crate::i18n::{is_german, set_german, tr};
use crate::symbols::{Category, Symbol, DIRS};
use crate::theme::{heading_font, strong_font, Theme, R_BUTTON, R_CARD, R_SMALL};
use crate::widgets::*;
use egui::{vec2, Align, Align2, Color32, CornerRadius, FontId, Key, KeyboardShortcut, Layout, Margin, Modifiers, Painter, Pos2, Rect, Response, RichText, Sense, Shadow, Stroke, StrokeKind, Ui, Vec2};

const BASE_FONT: f32 = 15.0;

impl AsciiCircuitApp {
    pub fn frame(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let t = self.theme();
        if self.applied_theme != Some(self.settings.dark) {
            t.apply(&ctx);
            self.applied_theme = Some(self.settings.dark);
        }
        set_german(self.settings.german);

        for r in self.io.poll() {
            self.handle_loaded(&ctx, r);
        }
        self.handle_keyboard(&ctx);

        let width = ctx.content_rect().width();
        let narrow = width < 760.0;
        let medium = !narrow && width < 1180.0;
        let tier = if narrow { 2 } else if medium { 1 } else { 0 };
        let side_w = if narrow { (width - 24.0).min(300.0) } else { 276.0 };
        let bar = |fill: Color32| egui::Frame::new().fill(fill).inner_margin(Margin::symmetric(14, 0));
        if tier != self.layout_tier {
            // Switching layout size: panels that slide in start closed, so the drawing stays visible.
            self.layout_tier = tier;
            self.drawer_left = false;
            self.drawer_right = false;
        }
        let left_open = if narrow { self.drawer_left } else { self.settings.left_open };
        let right_open = if narrow || medium { self.drawer_right } else { self.settings.right_open };

        egui::Panel::top("top_bar").exact_size(56.0).resizable(false).frame(bar(t.panel)).show_inside(ui, |ui| self.top_bar(ui, narrow, medium));
        egui::Panel::bottom("status_bar").exact_size(30.0).resizable(false).frame(bar(t.panel)).show_inside(ui, |ui| self.status_bar(ui));
        if left_open {
            egui::Panel::left("left_panel").exact_size(side_w).resizable(false).frame(bar(t.panel)).show_inside(ui, |ui| self.left_panel(ui));
        }
        if right_open && !(narrow && left_open) {
            egui::Panel::right("right_panel")
                .exact_size(if narrow { side_w } else { 268.0 })
                .resizable(false)
                .frame(bar(t.panel))
                .show_inside(ui, |ui| self.right_panel(ui));
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(t.bg).inner_margin(Margin::same(if narrow { 8 } else { 14 })))
            .show_inside(ui, |ui| self.canvas(ui));

        self.modals(&ctx);
        self.toast_ui(&ctx);
        self.run_actions(&ctx);
    }

    // ------------------------------------------------------------------ top bar

    fn top_bar(&mut self, ui: &mut Ui, narrow: bool, medium: bool) {
        let t = self.theme();
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (rect, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
            ui.painter().rect_filled(rect, CornerRadius::same(8), t.accent);
            paint_resistor_icon(ui.painter(), rect.shrink(6.0), Color32::WHITE, 1.6);
            ui.add_space(2.0);
            if !narrow || ui.available_width() > 340.0 {
                ui.label(RichText::new("ASCII Circuit").font(heading_font(16.5)).color(t.text));
            }
            if !narrow {
                pill(ui, &t, "Rust");
                ui.add_space(10.0);
            }
            // Menu buttons are flat in the bar; they only light up on hover.
            let w = &mut ui.visuals_mut().widgets;
            w.inactive.weak_bg_fill = Color32::TRANSPARENT;
            w.inactive.bg_stroke = Stroke::NONE;

            if narrow && icon_button(ui, &t, Icon::Panel, tr("Werkzeuge & Bauteile", "Tools & components"), self.drawer_left).clicked() {
                self.drawer_left = !self.drawer_left;
                self.drawer_right = false;
            }

            self.menus(ui, &t, narrow, medium);

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let export_label = if narrow {
                    "⬇ .txt".to_string()
                } else if medium {
                    "⬇  ASCII".to_string()
                } else {
                    format!("⬇  {}", tr("ASCII exportieren", "Export ASCII"))
                };
                if primary_button(ui, &t, &export_label).on_hover_text(tr("Als Textdatei speichern", "Save as a text file")).clicked() {
                    self.actions.push(Action::ExportAscii);
                }
                if !narrow && !medium && secondary_button(ui, &t, tr("Kopieren", "Copy")).on_hover_text(tr("Ganze Zeichnung als Text in die Zwischenablage", "Copy the whole drawing as text")).clicked() {
                    self.actions.push(Action::CopyAll);
                }
                ui.add_space(4.0);
                let right_active = if narrow || medium { self.drawer_right } else { self.settings.right_open };
                if icon_button(ui, &t, Icon::Sidebar, tr("Eigenschaften ein/aus", "Toggle properties"), right_active).clicked() {
                    if narrow {
                        self.drawer_right = !self.drawer_right;
                        self.drawer_left = false;
                    } else if medium {
                        self.drawer_right = !self.drawer_right;
                    } else {
                        self.settings.right_open = !self.settings.right_open;
                    }
                }
                let theme_icon = if self.settings.dark { Icon::Moon } else { Icon::Sun };
                if !narrow && icon_button(ui, &t, theme_icon, tr("Hell / Dunkel", "Light / dark"), false).clicked() {
                    self.settings.dark = !self.settings.dark;
                }
                if !narrow && !medium {
                    ui.add_space(4.0);
                    if icon_button(ui, &t, Icon::Redo, tr("Wiederholen", "Redo"), false).clicked() {
                        self.actions.push(Action::Redo);
                    }
                    if icon_button(ui, &t, Icon::Undo, tr("Rückgängig", "Undo"), false).clicked() {
                        self.actions.push(Action::Undo);
                    }
                    if let Some(name) = self.file_name.clone().or_else(|| self.io.current_name()) {
                        if ui.available_width() > 120.0 {
                            ui.add_space(6.0);
                            let dot = if self.dirty { " •" } else { "" };
                            ui.label(RichText::new(format!("{name}{dot}")).color(t.muted).size(12.5));
                        }
                    }
                }
            });
        });
    }

    fn menus(&mut self, ui: &mut Ui, t: &Theme, narrow: bool, _medium: bool) {
        let ctx = ui.ctx().clone();
        let sc = |m: Modifiers, k: Key| ctx.format_shortcut(&KeyboardShortcut::new(m, k));
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        let muted = t.muted;
        let item = |ui: &mut Ui, label: &str, shortcut: Option<String>, action: Action, actions: &mut Vec<Action>| {
            let mut b = egui::Button::new(label);
            if let Some(s) = shortcut {
                b = b.shortcut_text(RichText::new(s).color(muted));
            }
            if ui.add(b).clicked() {
                actions.push(action);
                ui.close();
            }
        };
        let mut actions = Vec::new();
        let menu_text = |s: &str| RichText::new(s).color(t.text2).size(13.5);

        ui.menu_button(menu_text(tr("Datei", "File")), |ui| {
            ui.set_min_width(250.0);
            item(ui, tr("Neu", "New"), Some(sc(cmd, Key::N)), Action::New, &mut actions);
            item(ui, tr("Öffnen …", "Open …"), Some(sc(cmd, Key::O)), Action::Open, &mut actions);
            ui.separator();
            item(ui, tr("Speichern", "Save"), Some(sc(cmd, Key::S)), Action::Save, &mut actions);
            item(ui, tr("Speichern unter …", "Save as …"), Some(sc(cmd_shift, Key::S)), Action::SaveAs, &mut actions);
            ui.separator();
            item(ui, tr("ASCII exportieren (.txt) …", "Export ASCII (.txt) …"), Some(sc(cmd, Key::E)), Action::ExportAscii, &mut actions);
            item(ui, tr("Als Bild exportieren (.svg) …", "Export as image (.svg) …"), None, Action::ExportSvg, &mut actions);
            item(ui, tr("ASCII-Text importieren …", "Import ASCII text …"), None, Action::ImportAscii, &mut actions);
            item(ui, tr("Ganze Zeichnung kopieren", "Copy whole drawing"), None, Action::CopyAll, &mut actions);
            ui.separator();
            item(ui, tr("Bauteil-Bibliothek importieren …", "Import component library …"), None, Action::ImportLibrary, &mut actions);
            item(ui, tr("Eigene Bauteile exportieren …", "Export my components …"), None, Action::ExportLibrary, &mut actions);
        });
        ui.menu_button(menu_text(tr("Bearbeiten", "Edit")), |ui| {
            ui.set_min_width(250.0);
            item(ui, tr("Rückgängig", "Undo"), Some(sc(cmd, Key::Z)), Action::Undo, &mut actions);
            item(ui, tr("Wiederholen", "Redo"), Some(sc(cmd_shift, Key::Z)), Action::Redo, &mut actions);
            ui.separator();
            item(ui, tr("Ausschneiden", "Cut"), Some(sc(cmd, Key::X)), Action::Cut, &mut actions);
            item(ui, tr("Kopieren", "Copy"), Some(sc(cmd, Key::C)), Action::Copy, &mut actions);
            item(ui, tr("Einfügen", "Paste"), Some(sc(cmd, Key::V)), Action::PasteInternal, &mut actions);
            item(ui, tr("Löschen", "Delete"), Some("Del".into()), Action::Delete, &mut actions);
            ui.separator();
            item(ui, tr("Alles auswählen", "Select all"), Some(sc(cmd, Key::A)), Action::SelectAll, &mut actions);
            item(ui, tr("Auswahl drehen", "Turn selection"), Some("R".into()), Action::RotateSelection, &mut actions);
            item(ui, tr("Auswahl spiegeln", "Mirror selection"), Some("M".into()), Action::MirrorSelection, &mut actions);
            ui.separator();
            item(ui, tr("Zeichnung leeren", "Clear drawing"), None, Action::ClearAll, &mut actions);
        });
        if !narrow {
            ui.menu_button(menu_text(tr("Ansicht", "View")), |ui| {
                ui.set_min_width(250.0);
                item(ui, tr("Vergrößern", "Zoom in"), Some(sc(cmd, Key::Plus)), Action::ZoomIn, &mut actions);
                item(ui, tr("Verkleinern", "Zoom out"), Some(sc(cmd, Key::Minus)), Action::ZoomOut, &mut actions);
                item(ui, tr("Originalgröße", "Actual size"), Some(sc(cmd, Key::Num0)), Action::ZoomReset, &mut actions);
                ui.separator();
                ui.checkbox(&mut self.settings.show_grid, tr("Raster anzeigen (G)", "Show grid (G)"));
                ui.checkbox(&mut self.settings.dark, tr("Dunkles Design", "Dark theme"));
                ui.separator();
                ui.label(RichText::new(tr("Sprache", "Language")).color(t.muted).size(12.0));
                ui.horizontal(|ui| {
                    if ui.selectable_label(is_german(), "Deutsch").clicked() {
                        self.settings.german = true;
                        set_german(true);
                    }
                    if ui.selectable_label(!is_german(), "English").clicked() {
                        self.settings.german = false;
                        set_german(false);
                    }
                });
                ui.separator();
                if ui.button(tr("ASCII-Vorschau …", "ASCII preview …")).clicked() {
                    self.modal = Modal::Ascii;
                    ui.close();
                }
            });
            ui.menu_button(menu_text(tr("Hilfe", "Help")), |ui| {
                ui.set_min_width(210.0);
                if ui.button(tr("Tastenkürzel", "Keyboard shortcuts")).clicked() {
                    self.modal = Modal::Shortcuts;
                    ui.close();
                }
                if ui.button(tr("Über ASCII Circuit", "About ASCII Circuit")).clicked() {
                    self.modal = Modal::About;
                    ui.close();
                }
            });
        }
        self.actions.extend(actions);
    }

    // ------------------------------------------------------------------ left panel

    fn left_panel(&mut self, ui: &mut Ui) {
        let t = self.theme();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(16.0);
            section_label(ui, &t, tr("WERKZEUGE", "TOOLS"));
            ui.add_space(2.0);
            let gap = 6.0;
            let tile_w = ((ui.available_width() - gap * 3.0) / 4.0).floor();
            for row in Tool::ALL.chunks(4) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = gap;
                    for tool in row {
                        let resp = tool_tile(ui, &t, tool.icon(), tool.label(), self.tool == *tool, vec2(tile_w, 58.0))
                            .on_hover_text(format!("{} ({})", tool.label(), tool.key()));
                        if resp.clicked() {
                            self.set_tool(*tool);
                            self.drawer_left = false;
                        }
                    }
                });
                ui.add_space(gap - ui.spacing().item_spacing.y);
            }

            ui.add_space(18.0);
            section_label(ui, &t, tr("BAUTEILE", "COMPONENTS"));
            ui.add_space(2.0);
            search_field(ui, &t, &mut self.search);
            ui.add_space(6.0);

            let needle = self.search.trim().to_lowercase();
            let matches = |s: &Symbol| needle.is_empty() || s.name_de.to_lowercase().contains(&needle) || s.name_en.to_lowercase().contains(&needle);
            let mut clicked: Option<SymRef> = None;
            let mut remove: Option<usize> = None;
            let mut more_actions = Vec::new();

            for cat in Category::ALL {
                let list: Vec<(SymRef, &Symbol)> = if cat == Category::User {
                    self.user_built.iter().enumerate().filter(|(_, s)| matches(s)).map(|(i, s)| (SymRef::User(i), s)).collect()
                } else {
                    self.builtin.iter().enumerate().filter(|(_, s)| s.category == cat && matches(s)).map(|(i, s)| (SymRef::Builtin(i), s)).collect()
                };
                if list.is_empty() && (cat != Category::User || !needle.is_empty()) {
                    continue;
                }
                let open_default = matches!(cat, Category::Passive | Category::Semiconductor | Category::Source);
                let mut header = egui::CollapsingHeader::new(RichText::new(format!(" {}", cat.label())).font(strong_font(13.0)).color(t.text))
                    .id_salt(("cat", cat))
                    .default_open(open_default);
                if !needle.is_empty() {
                    header = header.open(Some(true));
                }
                header.show(ui, |ui| {
                    ui.add_space(2.0);
                    let tile_w = ((ui.available_width() - gap) / 2.0).floor();
                    if cat == Category::User && list.is_empty() {
                        ui.label(
                            RichText::new(tr(
                                "Noch leer. Wähle etwas auf der Zeichenfläche aus und speichere es rechts als Bauteil, oder importiere eine Bibliothek.",
                                "Empty so far. Select part of the drawing and save it as a component on the right, or import a library.",
                            ))
                            .color(t.muted)
                            .size(12.0),
                        );
                    }
                    for row in list.chunks(2) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for (r, s) in row {
                                let selected = self.tool == Tool::Component && self.symbol == *r;
                                let resp = symbol_tile(ui, &t, s, selected, vec2(tile_w, 84.0));
                                if resp.clicked() {
                                    clicked = Some(*r);
                                }
                                if let SymRef::User(i) = r {
                                    let i = *i;
                                    resp.context_menu(|ui| {
                                        if ui.button(tr("Entfernen", "Remove")).clicked() {
                                            remove = Some(i);
                                            ui.close();
                                        }
                                    });
                                }
                            }
                        });
                        ui.add_space(gap - ui.spacing().item_spacing.y);
                    }
                    if cat == Category::User {
                        ui.horizontal(|ui| {
                            if ui.small_button(tr("Importieren …", "Import …")).clicked() {
                                more_actions.push(Action::ImportLibrary);
                            }
                            if !self.user_symbols.is_empty() && ui.small_button(tr("Exportieren …", "Export …")).clicked() {
                                more_actions.push(Action::ExportLibrary);
                            }
                        });
                    }
                });
            }
            self.actions.extend(more_actions);
            if let Some(r) = clicked {
                self.drawer_left = false;
                self.set_tool(Tool::Component);
                self.symbol = r;
                self.symbol_dir = self.symbol_ref(r).map(|s| s.default_dir).unwrap_or(0);
            }
            if let Some(i) = remove {
                self.actions.push(Action::RemoveUserSymbol(i));
            }
            ui.add_space(16.0);
        });
    }

    // ------------------------------------------------------------------ right panel

    fn right_panel(&mut self, ui: &mut Ui) {
        let t = self.theme();
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(16.0);
            section_label(ui, &t, tr("EIGENSCHAFTEN", "PROPERTIES"));
            ui.add_space(2.0);

            card(ui, &t, |ui| {
                ui.horizontal(|ui| {
                    let (r, _) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::hover());
                    ui.painter().rect_filled(r, CornerRadius::same(R_SMALL), t.accent_soft);
                    paint_tool_icon(ui.painter(), r.shrink(6.0), self.tool.icon(), t.link);
                    ui.label(RichText::new(self.tool.label()).font(heading_font(15.0)).color(t.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| kbd(ui, &t, self.tool.key()));
                });
                ui.add_space(2.0);
                ui.label(RichText::new(self.tool.hint()).color(t.muted).size(12.0));
                ui.add_space(2.0);
                self.tool_options(ui, &t);
            });

            if self.selection.is_some() || self.floating.is_some() {
                ui.add_space(10.0);
                card(ui, &t, |ui| self.selection_card(ui, &t));
            }

            ui.add_space(10.0);
            card(ui, &t, |ui| {
                card_title(ui, &t, tr("Zeichenfläche", "Canvas"));
                egui::Grid::new("canvas_size").num_columns(2).spacing(vec2(10.0, 8.0)).show(ui, |ui| {
                    ui.label(RichText::new(tr("Spalten", "Columns")).color(t.text2));
                    ui.add(egui::DragValue::new(&mut self.canvas_cols).range(8..=1000));
                    ui.end_row();
                    ui.label(RichText::new(tr("Zeilen", "Rows")).color(t.text2));
                    ui.add(egui::DragValue::new(&mut self.canvas_rows).range(4..=1000));
                    ui.end_row();
                });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    let changed = self.canvas_cols != self.grid.w || self.canvas_rows != self.grid.h;
                    if ui.add_enabled(changed, egui::Button::new(tr("Übernehmen", "Apply"))).clicked() {
                        self.actions.push(Action::ResizeCanvas);
                    }
                    if ui.button(tr("An Zeichnung anpassen", "Fit to drawing")).clicked() {
                        self.actions.push(Action::FitCanvas);
                    }
                });
                ui.add_space(2.0);
                ui.checkbox(&mut self.settings.show_grid, tr("Raster anzeigen", "Show grid"));
                ui.label(
                    RichText::new(tr("Rechtsklick auf die Fläche: Zeilen und Spalten einfügen oder löschen.", "Right-click the canvas to insert or delete rows and columns."))
                        .color(t.muted)
                        .size(12.0),
                );
            });

            ui.add_space(10.0);
            card(ui, &t, |ui| {
                card_title(ui, &t, tr("Ausgabe", "Output"));
                ui.label(
                    RichText::new(tr(
                        "Kopieren, als .txt oder als Bild (.svg) speichern. Beim Kopieren bekommen Word, Outlook und Co. die Zeichnung in Festbreitenschrift, damit keine Zeile verrutscht.",
                        "Copy, or save as .txt or as an image (.svg). When copying, Word, Outlook and the like get the drawing in a monospaced font, so no line shifts.",
                    ))
                    .color(t.muted)
                    .size(12.0),
                );
                ui.add_space(2.0);
                ui.checkbox(&mut self.settings.protect_indent, tr("Einrückung schützen (Teams, Outlook)", "Protect indentation (Teams, Outlook)"))
                    .on_hover_text(tr(
                        "Leerzeichen am Zeilenanfang werden als geschützte Leerzeichen kopiert. Sie sind gleich breit, werden aber von Teams, Outlook und Co. nicht entfernt, so verrutscht keine Zeile.",
                        "Spaces at the start of a line are copied as non-breaking spaces. They are just as wide, but Teams, Outlook and the like don't remove them, so no line shifts.",
                    ));
                ui.checkbox(&mut self.settings.copy_fenced, tr("Als Codeblock kopieren (```)", "Copy as code block (```)"))
                    .on_hover_text(tr(
                        "Für Chats, Foren, GitHub und Markdown: dort bleiben Leerzeichen und Spalten so nur in einem Codeblock erhalten.",
                        "For chats, forums, GitHub and Markdown: only a code block keeps spaces and columns there.",
                    ));
                ui.checkbox(&mut self.settings.unicode_lines, tr("Unicode-Linien  ─ │ ┌ ┐", "Unicode lines  ─ │ ┌ ┐"))
                    .on_hover_text(tr(
                        "Beim Kopieren und Exportieren werden - | . ' + zu durchgehenden Linien.",
                        "When copying and exporting, - | . ' + become solid lines.",
                    ));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button(tr("Vorschau", "Preview")).clicked() {
                        self.modal = Modal::Ascii;
                    }
                    if ui.button(tr("Kopieren", "Copy")).clicked() {
                        self.actions.push(Action::CopyAll);
                    }
                    if ui.button(tr("Als .txt", "As .txt")).clicked() {
                        self.actions.push(Action::ExportAscii);
                    }
                    if ui.button(tr("Als Bild", "As image")).clicked() {
                        self.actions.push(Action::ExportSvg);
                    }
                });
            });
            ui.add_space(16.0);
        });
    }

    fn tool_options(&mut self, ui: &mut Ui, t: &Theme) {
        let round = tr(". '  rund", ". '  round");
        let square = tr("+  eckig", "+  square");
        match self.tool {
            Tool::Wire => {
                option_label(ui, t, tr("Ecken", "Corners"));
                segmented(ui, t, &mut self.settings.wire.corner, &[(CornerStyle::Round, round), (CornerStyle::Plus, square)]);
                option_label(ui, t, tr("Kreuzungen", "Crossings"));
                segmented(ui, t, &mut self.settings.wire.cross, &[(CrossStyle::Over, tr("drüber", "over")), (CrossStyle::Hop, tr(")  Brücke", ")  hop"))]);
                ui.add_space(4.0);
                ui.checkbox(&mut self.settings.wire.junction_dots, tr("Abzweig mit Punkt  o", "Junction dot  o"));
            }
            Tool::Box => {
                option_label(ui, t, tr("Ecken", "Corners"));
                segmented(ui, t, &mut self.settings.box_corner, &[(CornerStyle::Round, round), (CornerStyle::Plus, square)]);
            }
            Tool::Component => {
                if let Some(sym) = self.symbol_ref(self.symbol).cloned() {
                    ui.add_space(4.0);
                    ui.label(RichText::new(sym.name()).font(strong_font(13.5)).color(t.text));
                    let art = &sym.variants[self.symbol_dir % 4];
                    let h = (art.h as f32 * 16.0 + 24.0).clamp(72.0, 180.0);
                    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
                    ui.painter().rect(rect, CornerRadius::same(R_BUTTON), t.canvas, t.hairline(), StrokeKind::Inside);
                    paint_art(ui.painter(), art, rect.shrink(12.0), t.warm, 15.0);
                    option_label(ui, t, tr("Richtung  (R dreht)", "Direction  (R turns)"));
                    let mut dir = self.symbol_dir % 4;
                    segmented(ui, t, &mut dir, &[(0, DIRS[0]), (1, DIRS[1]), (2, DIRS[2]), (3, DIRS[3])]);
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button(tr("Links drehen", "Turn left")).on_hover_text("Shift+R").clicked() {
                            dir = (dir + 3) % 4;
                        }
                        if ui.button(tr("Rechts drehen", "Turn right")).on_hover_text("R").clicked() {
                            dir = (dir + 1) % 4;
                        }
                    });
                    self.symbol_dir = dir;
                    ui.label(
                        RichText::new(tr(
                            "Schon gesetzte Bauteile drehst du mit dem Auswahl-Werkzeug: darauf zeigen und R drücken.",
                            "To turn components already placed, use the Select tool: point at one and press R.",
                        ))
                        .color(t.muted)
                        .size(12.0),
                    );
                } else {
                    ui.label(RichText::new(tr("Wähle links ein Bauteil.", "Pick a component on the left.")).color(t.muted));
                }
            }
            Tool::Pen => {
                option_label(ui, t, tr("Zeichen", "Character"));
                let resp = ui.add(egui::TextEdit::singleline(&mut self.settings.pen_char).font(FontId::monospace(16.0)).desired_width(44.0).char_limit(1));
                if resp.changed() && self.settings.pen_char.is_empty() {
                    self.settings.pen_char = " ".into();
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    for c in ["-", "|", "+", ".", "'", "o", "/", "\\", "*", "=", "#", "~", "_", "<", ">", "^", "v", "µ", "Ω"] {
                        let selected = self.settings.pen_char == c;
                        let b = egui::Button::new(RichText::new(c).monospace().size(14.0).color(if selected { Color32::WHITE } else { t.text2 }))
                            .fill(if selected { t.accent } else { t.raised })
                            .corner_radius(CornerRadius::same(R_SMALL))
                            .min_size(vec2(28.0, 28.0));
                        if ui.add(b).clicked() {
                            self.settings.pen_char = c.to_string();
                        }
                    }
                });
            }
            Tool::Eraser => {
                option_label(ui, t, tr("Größe", "Size"));
                ui.add(egui::Slider::new(&mut self.settings.eraser_size, 1..=6).suffix(tr(" Zellen", " cells")));
            }
            Tool::Select => {
                ui.add_space(2.0);
                ui.label(
                    RichText::new(tr(
                        "Bauteil drehen: mit der Maus darauf zeigen und R drücken (Shift+R dreht zurück), Doppelklick wählt es aus, oder Rechtsklick darauf.",
                        "Turn a component: point at it and press R (Shift+R turns back), double-click selects it, or right-click it.",
                    ))
                    .color(t.text2)
                    .size(12.0),
                );
            }
            Tool::Text | Tool::Line => {}
        }
    }

    fn selection_card(&mut self, ui: &mut Ui, t: &Theme) {
        if let Some(f) = &self.floating {
            card_title(ui, t, tr("Wird platziert", "Placing"));
            ui.label(RichText::new(format!("{} × {}", f.art.w, f.art.h)).color(t.muted).size(12.0));
            ui.label(RichText::new(tr("Klicken legt ab · R dreht · M spiegelt · Esc bricht ab", "Click to drop · R turns · M mirrors · Esc cancels")).color(t.muted).size(12.0));
            return;
        }
        let Some(sel) = self.selection else { return };
        card_title(ui, t, tr("Auswahl", "Selection"));
        ui.label(
            RichText::new(format!("{} {} · {} {} · {} × {}", tr("Spalte", "Column"), sel.x0 + 1, tr("Zeile", "Row"), sel.y0 + 1, sel.width(), sel.height()))
                .color(t.muted)
                .size(12.0),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (label, action) in [
                (tr("Rechts drehen", "Turn right"), Action::RotateSelection),
                (tr("Links drehen", "Turn left"), Action::RotateSelectionBack),
                (tr("Spiegeln", "Mirror"), Action::MirrorSelection),
                (tr("Kopieren", "Copy"), Action::Copy),
                (tr("Ausschneiden", "Cut"), Action::Cut),
                (tr("Löschen", "Delete"), Action::Delete),
            ] {
                if ui.button(label).clicked() {
                    self.actions.push(action);
                }
            }
        });
        option_label(ui, t, tr("Als eigenes Bauteil speichern", "Save as my component"));
        ui.horizontal(|ui| {
            let w = (ui.available_width() - 96.0).max(80.0);
            ui.add(egui::TextEdit::singleline(&mut self.new_component_name).hint_text(tr("Name", "Name")).desired_width(w));
            if ui.button(tr("Speichern", "Save")).clicked() {
                self.actions.push(Action::SaveAsComponent);
            }
        });
    }

    // ------------------------------------------------------------------ status bar

    fn status_bar(&mut self, ui: &mut Ui) {
        let t = self.theme();
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let (r, _) = ui.allocate_exact_size(vec2(7.0, 7.0), Sense::hover());
            ui.painter().circle_filled(r.center(), 3.5, if self.dirty { t.gold } else { Color32::from_rgb(0x3f, 0xb9, 0x50) });
            let hint = if self.floating.is_some() {
                tr("Klicken legt ab · R dreht · M spiegelt · Esc bricht ab", "Click to drop · R turns · M mirrors · Esc cancels")
            } else {
                self.tool.hint()
            };
            if ui.available_width() > 700.0 {
                ui.label(RichText::new(hint).color(t.muted).size(12.0));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                let flat = |s: String, c: Color32| egui::Button::new(RichText::new(s).color(c).size(12.5)).frame(false);
                if ui.add(flat("+".into(), t.text2)).on_hover_text(tr("Vergrößern", "Zoom in")).clicked() {
                    self.actions.push(Action::ZoomIn);
                }
                if ui.add(flat(format!("{:.0} %", self.settings.zoom * 100.0), t.text2)).on_hover_text(tr("Originalgröße", "Actual size")).clicked() {
                    self.actions.push(Action::ZoomReset);
                }
                if ui.add(flat("−".into(), t.text2)).on_hover_text(tr("Verkleinern", "Zoom out")).clicked() {
                    self.actions.push(Action::ZoomOut);
                }
                ui.add_space(8.0);
                ui.label(RichText::new(format!("{} × {}", self.grid.w, self.grid.h)).color(t.muted).size(12.0));
                if let Some((x, y)) = self.caret.or(self.hover) {
                    ui.add_space(8.0);
                    ui.label(RichText::new(format!("{} {} · {} {}", tr("Sp", "Col"), x + 1, tr("Z", "Row"), y + 1)).color(t.text2).size(12.0).monospace());
                }
            });
        });
    }

    // ------------------------------------------------------------------ canvas

    fn canvas(&mut self, ui: &mut Ui) {
        let t = self.theme();
        let fs = (BASE_FONT * self.settings.zoom * 2.0).round() / 2.0;
        let cell = vec2(fs * 0.6, (fs * 1.25).round());
        let pad = 20.0;
        let content = vec2(self.grid.w as f32 * cell.x + pad * 2.0, self.grid.h as f32 * cell.y + pad * 2.0);

        // Ctrl/⌘ + scroll or pinch zooms.
        if ui.rect_contains_pointer(ui.max_rect()) {
            let zoom = ui.input(|i| i.zoom_delta());
            if (zoom - 1.0).abs() > 0.001 {
                self.settings.zoom = (self.settings.zoom * zoom).clamp(0.5, 3.0);
            }
        }

        egui::Frame::new().fill(t.canvas).stroke(t.hairline()).corner_radius(CornerRadius::same(R_CARD)).show(ui, |ui| {
            ui.set_min_size(ui.available_size());
            let mut area = egui::ScrollArea::both().auto_shrink([false, false]);
            if self.scroll_to_origin {
                area = area.scroll_offset(Vec2::ZERO);
                self.scroll_to_origin = false;
            } else if let Some(to) = self.pan_to.take() {
                area = area.scroll_offset(to);
            }
            let out = area.show(ui, |ui| {
                let (resp, painter) = ui.allocate_painter(content.max(ui.available_size()), Sense::click_and_drag());
                let origin = resp.rect.min + vec2(pad, pad);
                self.canvas_interact(ui, &resp, origin, cell);
                self.canvas_paint(ui, &painter, origin, cell, fs, &t);
                let ctx_cell = self.context_cell;
                let ctx_part = self.context_component.and_then(|p| self.symbol_ref(p.sym).map(|s| s.name().to_string()));
                let mut picked = Vec::new();
                resp.context_menu(|ui| {
                    let Some((x, y)) = ctx_cell else { return };
                    ui.set_min_width(210.0);
                    ui.label(RichText::new(format!("{} {} · {} {}", tr("Spalte", "Column"), x + 1, tr("Zeile", "Row"), y + 1)).color(t.muted).size(12.0));
                    ui.separator();
                    let mut pick = |ui: &mut Ui, label: &str, a: Action| {
                        if ui.button(label).clicked() {
                            picked.push(a);
                            ui.close();
                        }
                    };
                    if let Some(name) = &ctx_part {
                        ui.label(RichText::new(name).font(crate::theme::strong_font(12.5)).color(t.text));
                        pick(ui, tr("Rechts drehen   (R)", "Turn right   (R)"), Action::RotateComponentAt((x, y), 1));
                        pick(ui, tr("Links drehen   (Shift+R)", "Turn left   (Shift+R)"), Action::RotateComponentAt((x, y), 3));
                        pick(ui, tr("Bauteil auswählen", "Select component"), Action::SelectComponentAt((x, y)));
                        ui.separator();
                    }
                    pick(ui, tr("Zeile einfügen", "Insert row"), Action::InsertRow(y));
                    pick(ui, tr("Zeile löschen", "Delete row"), Action::DeleteRow(y));
                    pick(ui, tr("Spalte einfügen", "Insert column"), Action::InsertCol(x));
                    pick(ui, tr("Spalte löschen", "Delete column"), Action::DeleteCol(x));
                    ui.separator();
                    pick(ui, tr("Einfügen", "Paste"), Action::PasteInternal);
                    pick(ui, tr("Alles auswählen", "Select all"), Action::SelectAll);
                    pick(ui, tr("Ganze Zeichnung kopieren", "Copy whole drawing"), Action::CopyAll);
                });
                self.actions.extend(picked);
            });
            self.canvas_offset = out.state.offset;
        });
    }

    fn cell_at(&self, pos: Pos2, origin: Pos2, cell: Vec2) -> (i32, i32) {
        let x = ((pos.x - origin.x) / cell.x).floor() as i32;
        let y = ((pos.y - origin.y) / cell.y).floor() as i32;
        (x.clamp(0, self.grid.w as i32 - 1), y.clamp(0, self.grid.h as i32 - 1))
    }

    fn canvas_interact(&mut self, ui: &Ui, resp: &Response, origin: Pos2, cell: Vec2) {
        self.hover = resp.hover_pos().map(|p| self.cell_at(p, origin, cell));
        let pointer = ui.input(|i| i.pointer.interact_pos().or(i.pointer.hover_pos()));
        let current = pointer.map(|p| self.cell_at(p, origin, cell));
        let press_cell = ui.input(|i| i.pointer.press_origin()).map(|p| self.cell_at(p, origin, cell));
        let shift = ui.input(|i| i.modifiers.shift);

        if resp.secondary_clicked() {
            self.context_cell = current;
            self.context_component = current.and_then(|c| self.component_at(c));
        }
        // Double-click on a component selects it (with the tools where a click draws nothing).
        if resp.double_clicked() && matches!(self.tool, Tool::Select | Tool::Wire | Tool::Line | Tool::Box) && self.floating.is_none() {
            if let Some(c) = current {
                if let Some(p) = self.component_at(c) {
                    self.set_tool(Tool::Select);
                    self.selection = Some(p.rect());
                    return;
                }
            }
        }

        // Move the view: drag with the middle mouse button, or hold Space and drag.
        let space = self.caret.is_none() && !ui.ctx().egui_wants_keyboard_input() && ui.input(|i| i.key_down(egui::Key::Space));
        if resp.dragged_by(egui::PointerButton::Middle) || (space && resp.dragged_by(egui::PointerButton::Primary)) {
            let delta = ui.input(|i| i.pointer.delta());
            self.pan_to = Some((self.canvas_offset - delta).max(Vec2::ZERO));
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            return;
        }
        if space && resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
            return;
        }

        if resp.hovered() {
            let over_selection = self.selection.zip(self.hover).map(|(s, h)| s.contains(h)).unwrap_or(false);
            let icon = match self.tool {
                _ if self.floating.is_some() => egui::CursorIcon::Grabbing,
                Tool::Text => egui::CursorIcon::Text,
                Tool::Select if over_selection => egui::CursorIcon::Grab,
                Tool::Select if self.drag == Drag::None && self.hover.and_then(|h| self.component_at(h)).is_some() => egui::CursorIcon::PointingHand,
                Tool::Select => egui::CursorIcon::Default,
                _ => egui::CursorIcon::Crosshair,
            };
            ui.ctx().set_cursor_icon(icon);
        }

        // A pasted block follows the pointer and lands with a click.
        if self.floating.is_some() && self.drag != Drag::Moving {
            if resp.clicked() {
                if let Some(c) = current {
                    self.put_floating(c);
                }
            }
            return;
        }

        match self.tool {
            Tool::Select => {
                if resp.drag_started() {
                    let start = press_cell.or(current).unwrap_or((0, 0));
                    if self.selection.map(|s| s.contains(start)).unwrap_or(false) {
                        // Drag the selection.
                        self.lift_selection(start);
                        self.drag = Drag::Moving;
                    } else if let Some(p) = self.component_at(start) {
                        // Drag a component straight away, without selecting it first.
                        self.selection = Some(p.rect());
                        self.lift_selection(start);
                        self.drag = Drag::Moving;
                    } else {
                        // Draw a selection rectangle.
                        self.drag = Drag::From(start);
                        self.selection = Some(CellRect::from_points(start, start));
                    }
                }
                if resp.dragged() {
                    if let (Drag::From(a), Some(b)) = (self.drag, current) {
                        self.selection = Some(CellRect::from_points(a, b));
                    }
                }
                if resp.drag_stopped() {
                    if self.drag == Drag::Moving {
                        if let Some(c) = current {
                            self.put_floating(c);
                        }
                    }
                    self.drag = Drag::None;
                }
                if resp.clicked() {
                    // A click selects what is under the pointer: a component, else a word or
                    // a straight piece of wire. Inside the current selection it keeps it.
                    self.selection = match current {
                        Some(c) => match self.component_at(c) {
                            Some(p) => Some(p.rect()),
                            None if self.selection.map(|s| s.contains(c)).unwrap_or(false) => self.selection,
                            None => self.piece_at(c),
                        },
                        None => None,
                    };
                }
            }
            Tool::Component => {
                if resp.clicked() {
                    if let (Some(c), Some(art)) = (current, self.current_art()) {
                        self.checkpoint();
                        let grab = ((art.w as i32 - 1) / 2, (art.h as i32 - 1) / 2);
                        self.grid.stamp(&art, c.0 - grab.0, c.1 - grab.1);
                    }
                }
            }
            Tool::Wire | Tool::Line | Tool::Box => {
                if resp.drag_started() {
                    self.drag = Drag::From(press_cell.or(current).unwrap_or((0, 0)));
                    self.wire_horizontal_first = None;
                }
                if let (Drag::From(a), Some(b)) = (self.drag, current) {
                    if self.wire_horizontal_first.is_none() && b != a {
                        self.wire_horizontal_first = Some((b.0 - a.0).abs() >= (b.1 - a.1).abs());
                    }
                    if resp.drag_stopped() {
                        let next = self.preview_for(a, b, shift);
                        self.checkpoint();
                        self.grid = next;
                    }
                }
                if resp.drag_stopped() {
                    self.drag = Drag::None;
                }
            }
            Tool::Text => {
                if resp.clicked() || resp.drag_started() {
                    if let Some(c) = press_cell.or(current) {
                        self.caret = Some(c);
                        self.caret_line_start = c.0;
                        self.caret_needs_checkpoint = true;
                    }
                }
            }
            Tool::Pen | Tool::Eraser => {
                let down = resp.is_pointer_button_down_on() && ui.input(|i| i.pointer.primary_down());
                if down {
                    if let Some(c) = current {
                        let last = match self.drag {
                            Drag::Stroke(l) => l,
                            _ => {
                                self.checkpoint();
                                c
                            }
                        };
                        self.paint_stroke(last, c);
                        self.drag = Drag::Stroke(c);
                    }
                } else if matches!(self.drag, Drag::Stroke(_)) {
                    self.drag = Drag::None;
                }
            }
        }
    }

    fn canvas_paint(&self, ui: &Ui, painter: &Painter, origin: Pos2, cell: Vec2, fs: f32, t: &Theme) {
        let clip = painter.clip_rect();
        let font = FontId::monospace(fs);
        let gw = self.grid.w as i32;
        let gh = self.grid.h as i32;
        let x_from = (((clip.min.x - origin.x) / cell.x).floor() as i32).clamp(0, gw);
        let x_to = (((clip.max.x - origin.x) / cell.x).ceil() as i32).clamp(0, gw);
        let y_from = (((clip.min.y - origin.y) / cell.y).floor() as i32).clamp(0, gh);
        let y_to = (((clip.max.y - origin.y) / cell.y).ceil() as i32).clamp(0, gh);
        let cell_rect = |x: i32, y: i32| Rect::from_min_size(origin + vec2(x as f32 * cell.x, y as f32 * cell.y), cell);

        // Sheet outline.
        let sheet = Rect::from_min_size(origin, vec2(gw as f32 * cell.x, gh as f32 * cell.y));
        painter.rect_stroke(sheet.expand(8.0), CornerRadius::same(R_SMALL), Stroke::new(1.0, t.grid_dot), StrokeKind::Outside);

        // Live preview of the wire, line or box being drawn.
        let shift = ui.input(|i| i.modifiers.shift);
        let preview = match (self.tool, self.drag, ui.input(|i| i.pointer.interact_pos())) {
            (Tool::Wire | Tool::Line | Tool::Box, Drag::From(a), Some(p)) => Some(self.preview_for(a, self.cell_at(p, origin, cell), shift)),
            _ => None,
        };
        let shown = preview.as_ref().unwrap_or(&self.grid);

        let dot_r = (0.9 * self.settings.zoom).clamp(0.6, 1.4);
        for y in y_from..y_to {
            for x in x_from..x_to {
                let c = shown.get(x, y);
                let r = cell_rect(x, y);
                if c == ' ' {
                    if self.settings.show_grid {
                        let major = x % 10 == 0 && y % 5 == 0;
                        painter.circle_filled(r.center(), if major { dot_r * 1.6 } else { dot_r }, if major { t.grid_major } else { t.grid_dot });
                    }
                    continue;
                }
                let changed = preview.is_some() && self.grid.get(x, y) != c;
                painter.text(r.center(), Align2::CENTER_CENTER, c, font.clone(), if changed { t.warm } else { t.ink });
            }
        }

        // Selection.
        if let Some(sel) = self.selection {
            let r = cell_rect(sel.x0, sel.y0).union(cell_rect(sel.x1, sel.y1));
            painter.rect(r.expand(1.0), CornerRadius::same(4), t.accent.gamma_multiply(0.12), Stroke::new(1.5, t.accent), StrokeKind::Outside);
            for corner in [r.left_top(), r.right_top(), r.left_bottom(), r.right_bottom()] {
                painter.rect_filled(Rect::from_center_size(corner, vec2(6.0, 6.0)), CornerRadius::same(2), t.accent);
            }
        }

        // Ghost of what would be placed.
        let ghost: Option<(Art, (i32, i32))> = if let Some(f) = &self.floating {
            let at = self.hover.or_else(|| ui.input(|i| i.pointer.interact_pos()).map(|p| self.cell_at(p, origin, cell)));
            at.map(|c| (f.art.clone(), (c.0 - f.grab.0, c.1 - f.grab.1)))
        } else if self.tool == Tool::Component {
            match (self.hover, self.current_art()) {
                (Some(c), Some(art)) => {
                    let grab = ((art.w as i32 - 1) / 2, (art.h as i32 - 1) / 2);
                    Some((art, (c.0 - grab.0, c.1 - grab.1)))
                }
                _ => None,
            }
        } else {
            None
        };
        if let Some((art, (gx, gy))) = ghost {
            let spans = art.row_spans();
            let bbox = cell_rect(gx, gy).union(cell_rect(gx + art.w as i32 - 1, gy + art.h as i32 - 1));
            painter.rect(bbox.expand(3.0), CornerRadius::same(5), t.warm_soft, Stroke::new(1.0, t.warm.gamma_multiply(0.5)), StrokeKind::Outside);
            for (ay, span) in spans.iter().enumerate() {
                let Some((a, b)) = *span else { continue };
                for ax in a..=b {
                    let r = cell_rect(gx + ax as i32, gy + ay as i32);
                    painter.rect_filled(r, CornerRadius::ZERO, t.canvas.gamma_multiply(0.85));
                    let c = art.get(ax, ay);
                    if c != ' ' {
                        painter.text(r.center(), Align2::CENTER_CENTER, c, font.clone(), t.warm);
                    }
                }
            }
        }

        // Select tool: outline the component under the pointer, so it's clear a click picks it.
        if self.tool == Tool::Select && self.floating.is_none() && self.drag == Drag::None {
            if let Some(p) = self.hover.and_then(|h| self.component_at(h)) {
                let r = p.rect();
                if self.selection != Some(r) {
                    let rect = cell_rect(r.x0, r.y0).union(cell_rect(r.x1, r.y1));
                    painter.rect(rect.expand(2.0), CornerRadius::same(4), t.accent.gamma_multiply(0.06), Stroke::new(1.0, t.accent.gamma_multiply(0.55)), StrokeKind::Outside);
                }
            }
        }

        // Pointer cell.
        if let Some((x, y)) = self.hover {
            if matches!(self.tool, Tool::Wire | Tool::Line | Tool::Box | Tool::Pen | Tool::Eraser | Tool::Text) && self.floating.is_none() {
                let size = if self.tool == Tool::Eraser { self.settings.eraser_size.max(1) } else { 1 };
                let half = (size - 1) / 2;
                let r = cell_rect(x - half, y - half).union(cell_rect(x - half + size - 1, y - half + size - 1));
                let color = if self.tool == Tool::Eraser { t.warm } else { t.accent };
                painter.rect_stroke(r, CornerRadius::same(2), Stroke::new(1.2, color), StrokeKind::Outside);
            }
        }

        // Text caret.
        if let Some((x, y)) = self.caret {
            let r = cell_rect(x, y);
            let time = ui.input(|i| i.time);
            painter.rect_filled(r, CornerRadius::same(2), t.accent.gamma_multiply(0.18));
            if (time * 1.6).fract() < 0.6 {
                painter.rect_filled(Rect::from_min_size(r.left_top(), vec2(2.0, r.height())), CornerRadius::ZERO, t.accent);
            }
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    // ------------------------------------------------------------------ dialogs

    fn modals(&mut self, ctx: &egui::Context) {
        if self.modal == Modal::None {
            return;
        }
        let t = self.theme();
        let frame = egui::Frame::new()
            .fill(t.card)
            .stroke(t.hairline())
            .corner_radius(CornerRadius::same(R_CARD))
            .inner_margin(Margin::same(22))
            .shadow(Shadow { offset: [0, 24], blur: 60, spread: 0, color: Color32::from_black_alpha(160) });
        let modal = egui::Modal::new(egui::Id::new("modal")).frame(frame).backdrop_color(Color32::from_black_alpha(150));
        let screen = ctx.content_rect();
        let max_w = (screen.width() - 80.0).clamp(240.0, 720.0);
        let mut close = false;
        let mut new_actions = Vec::new();
        let which = self.modal;
        let resp = modal.show(ctx, |ui| match which {
            Modal::ConfirmNew => {
                ui.set_max_width(max_w.min(380.0));
                ui.label(RichText::new(tr("Neue Zeichnung?", "New drawing?")).font(heading_font(18.0)).color(t.text));
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr("Die aktuelle Zeichnung hat ungespeicherte Änderungen. Mit Rückgängig kommst du zurück.", "The current drawing has unsaved changes. Undo brings it back."))
                        .color(t.text2),
                );
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if primary_button(ui, &t, tr("Neu anfangen", "Start new")).clicked() {
                        new_actions.push(Action::NewConfirmed);
                        close = true;
                    }
                    if secondary_button(ui, &t, tr("Abbrechen", "Cancel")).clicked() {
                        close = true;
                    }
                });
            }
            Modal::Ascii => {
                ui.set_width(max_w);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(tr("ASCII-Vorschau", "ASCII preview")).font(heading_font(18.0)).color(t.text));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if secondary_button(ui, &t, tr("Schließen", "Close")).clicked() {
                            close = true;
                        }
                        if primary_button(ui, &t, tr("Kopieren", "Copy")).clicked() {
                            new_actions.push(Action::CopyAll);
                        }
                    });
                });
                ui.add_space(8.0);
                let text = self.output_text();
                ui.checkbox(&mut self.settings.unicode_lines, tr("Unicode-Linien  ─ │ ┌ ┐", "Unicode lines  ─ │ ┌ ┐"));
                ui.add_space(6.0);
                egui::Frame::new().fill(t.canvas).corner_radius(CornerRadius::same(R_BUTTON)).inner_margin(Margin::same(14)).stroke(t.hairline()).show(ui, |ui| {
                    egui::ScrollArea::both().max_height((screen.height() - 220.0).max(160.0)).auto_shrink([false, true]).show(ui, |ui| {
                        if text.is_empty() {
                            ui.label(RichText::new(tr("Die Zeichnung ist leer.", "The drawing is empty.")).color(t.muted));
                        } else {
                            ui.add(egui::Label::new(RichText::new(text).font(FontId::monospace(13.0)).color(t.ink)).extend());
                        }
                    });
                });
            }
            Modal::About => {
                ui.set_max_width(max_w.min(460.0));
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(vec2(36.0, 36.0), Sense::hover());
                    ui.painter().rect_filled(rect, CornerRadius::same(10), t.accent);
                    paint_resistor_icon(ui.painter(), rect.shrink(8.0), Color32::WHITE, 2.0);
                    ui.label(RichText::new("ASCII Circuit").font(heading_font(20.0)).color(t.text));
                });
                ui.add_space(8.0);
                ui.label(
                    RichText::new(tr(
                        "Elektronische Schaltungen mit ASCII-Zeichen zeichnen. Läuft auf macOS, Linux, Windows und im Browser – geschrieben in Rust.",
                        "Draw electronic circuits with ASCII characters. Runs on macOS, Linux, Windows and in the browser – written in Rust.",
                    ))
                    .color(t.text2),
                );
                ui.add_space(6.0);
                ui.label(
                    RichText::new(tr(
                        "Die Idee stammt vom Zeichenprogramm AACircuit von Andreas Weber und seiner Python-Version. Diese App ist eine eigenständige Neuentwicklung.",
                        "The idea comes from Andreas Weber's AACircuit drawing program and its Python version. This app is an independent rewrite.",
                    ))
                    .color(t.muted)
                    .size(12.5),
                );
                ui.add_space(14.0);
                if secondary_button(ui, &t, tr("Schließen", "Close")).clicked() {
                    close = true;
                }
            }
            Modal::Shortcuts => {
                ui.set_max_width(max_w.min(500.0));
                ui.label(RichText::new(tr("Tastenkürzel", "Keyboard shortcuts")).font(heading_font(18.0)).color(t.text));
                ui.add_space(8.0);
                let rows: [(&str, &str); 14] = [
                    ("V C W L B T P E", tr("Werkzeuge", "Tools")),
                    ("R / Shift+R", tr("Bauteil rechts / links drehen (auch schon gesetzte: darauf zeigen)", "Turn component right / left (placed ones too: point at it)")),
                    ("M", tr("Auswahl spiegeln", "Mirror selection")),
                    ("Shift", tr("Knick der Leitung wechseln (beim Ziehen)", "Flip the wire's bend (while dragging)")),
                    ("← ↑ → ↓", tr("Auswahl um eine Zelle schieben", "Nudge selection by one cell")),
                    ("Entf / Del", tr("Auswahl löschen", "Delete selection")),
                    ("Esc", tr("Abbrechen", "Cancel")),
                    ("G", tr("Raster ein/aus", "Grid on/off")),
                    ("⌘/Ctrl + Z / ⇧Z", tr("Rückgängig / Wiederholen", "Undo / redo")),
                    ("⌘/Ctrl + C / X / V", tr("Kopieren / Ausschneiden / Einfügen", "Copy / cut / paste")),
                    ("⌘/Ctrl + S / O / N", tr("Speichern / Öffnen / Neu", "Save / open / new")),
                    ("⌘/Ctrl + E", tr("ASCII exportieren", "Export ASCII")),
                    ("⌘/Ctrl + Mausrad", tr("Zoomen", "Zoom")),
                    ("Leertaste + Ziehen", tr("Ansicht verschieben (auch mittlere Maustaste)", "Move the view (or middle mouse button)")),
                ];
                egui::Grid::new("shortcuts").num_columns(2).spacing(vec2(16.0, 8.0)).show(ui, |ui| {
                    for (k, d) in rows {
                        kbd(ui, &t, k);
                        ui.label(RichText::new(d).color(t.text2));
                        ui.end_row();
                    }
                });
                ui.add_space(14.0);
                if secondary_button(ui, &t, tr("Schließen", "Close")).clicked() {
                    close = true;
                }
            }
            Modal::None => {}
        });
        self.actions.extend(new_actions);
        if close || resp.should_close() {
            self.modal = Modal::None;
        }
    }

    fn toast_ui(&mut self, ctx: &egui::Context) {
        let Some((text, at)) = self.toast.clone() else { return };
        let age = ctx.input(|i| i.time) - at;
        if age > 2.6 {
            self.toast = None;
            return;
        }
        ctx.request_repaint();
        let t = self.theme();
        let alpha = ((2.6 - age) / 0.3).clamp(0.0, 1.0) as f32;
        egui::Area::new(egui::Id::new("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -48.0))
            .order(egui::Order::Foreground)
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(t.raised)
                    .stroke(Stroke::new(1.0, t.accent.gamma_multiply(0.5)))
                    .corner_radius(CornerRadius::same(R_BUTTON))
                    .inner_margin(Margin::symmetric(16, 10))
                    .shadow(Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(120) })
                    .multiply_with_opacity(alpha)
                    .show(ui, |ui| {
                        ui.label(RichText::new(text).color(t.text.gamma_multiply(alpha)).size(13.0));
                    });
            });
    }
}
