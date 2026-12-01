//! The application state and everything it can do (no drawing of the interface here; see view.rs).

use crate::draw::{CornerStyle, WireStyle};
use crate::grid::{Art, CellRect, Grid};
use crate::i18n::{set_german, tr};
use crate::io::{self, FileIo, Loaded, Purpose};
use crate::symbols::{self, LibraryFile, Symbol, UserSymbol};
use crate::theme::Theme;
use crate::widgets::ToolIcon;
use egui::{Event, Key, Modifiers};
use serde::{Deserialize, Serialize};

pub const DEFAULT_COLS: usize = 120;
pub const DEFAULT_ROWS: usize = 60;
const UNDO_LIMIT: usize = 200;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tool {
    Select,
    Component,
    Wire,
    Line,
    Box,
    Text,
    Pen,
    Eraser,
}

impl Tool {
    pub const ALL: [Tool; 8] = [Tool::Select, Tool::Component, Tool::Wire, Tool::Line, Tool::Box, Tool::Text, Tool::Pen, Tool::Eraser];

    pub fn label(&self) -> &'static str {
        match self {
            Tool::Select => tr("Auswahl", "Select"),
            Tool::Component => tr("Bauteil", "Component"),
            Tool::Wire => tr("Leitung", "Wire"),
            Tool::Line => tr("Linie", "Line"),
            Tool::Box => tr("Rahmen", "Box"),
            Tool::Text => tr("Text", "Text"),
            Tool::Pen => tr("Zeichen", "Character"),
            Tool::Eraser => tr("Radierer", "Eraser"),
        }
    }

    pub fn icon(&self) -> ToolIcon {
        match self {
            Tool::Select => ToolIcon::Select,
            Tool::Component => ToolIcon::Component,
            Tool::Wire => ToolIcon::Wire,
            Tool::Line => ToolIcon::Line,
            Tool::Box => ToolIcon::Box,
            Tool::Text => ToolIcon::Text,
            Tool::Pen => ToolIcon::Pen,
            Tool::Eraser => ToolIcon::Eraser,
        }
    }

    pub fn key(&self) -> &'static str {
        match self {
            Tool::Select => "V",
            Tool::Component => "C",
            Tool::Wire => "W",
            Tool::Line => "L",
            Tool::Box => "B",
            Tool::Text => "T",
            Tool::Pen => "P",
            Tool::Eraser => "E",
        }
    }

    pub fn hint(&self) -> &'static str {
        match self {
            Tool::Select => tr(
                "Klick wählt Bauteil, Wort oder Leitungsstück · Ziehen auf freier Fläche wählt einen Bereich · Bauteil oder Auswahl ziehen verschiebt · R dreht",
                "Click selects a component, word or piece of wire · drag on empty space selects an area · drag a component or selection to move it · R turns",
            ),
            Tool::Component => tr("Klicken setzt das Bauteil · R dreht · Esc beendet", "Click to place · R turns · Esc stops"),
            Tool::Wire => tr("Ziehen zeichnet eine Leitung mit Knick · Shift wechselt den Knick", "Drag to draw a wire with one bend · Shift flips the bend"),
            Tool::Line => tr("Ziehen zeichnet eine gerade Linie aus - | / \\", "Drag to draw a straight line of - | / \\"),
            Tool::Box => tr("Ziehen zeichnet einen Rahmen", "Drag to draw a box"),
            Tool::Text => tr("Klicken und tippen · Enter neue Zeile · Esc beendet", "Click and type · Enter for a new line · Esc stops"),
            Tool::Pen => tr("Klicken oder ziehen setzt das gewählte Zeichen", "Click or drag to put the chosen character"),
            Tool::Eraser => tr("Klicken oder ziehen radiert", "Click or drag to erase"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SymRef {
    Builtin(usize),
    User(usize),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub dark: bool,
    pub german: bool,
    pub zoom: f32,
    pub show_grid: bool,
    pub wire: WireStyle,
    pub box_corner: CornerStyle,
    pub pen_char: String,
    pub eraser_size: i32,
    /// Copy and export with Unicode box-drawing lines instead of - | . '
    pub unicode_lines: bool,
    /// Wrap copied text in ``` (for chats, forums and Markdown).
    pub copy_fenced: bool,
    /// Turn spaces at the start of lines into non-breaking spaces when copying,
    /// because Teams, Outlook and others remove ordinary leading spaces.
    pub protect_indent: bool,
    pub left_open: bool,
    pub right_open: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            dark: true,
            german: true,
            zoom: 1.0,
            show_grid: true,
            wire: WireStyle::default(),
            box_corner: CornerStyle::Round,
            pen_char: "*".into(),
            eraser_size: 1,
            unicode_lines: false,
            copy_fenced: false,
            protect_indent: true,
            left_open: true,
            right_open: true,
        }
    }
}

#[derive(Serialize, Deserialize)]
pub struct Persisted {
    pub grid: Grid,
    pub settings: Settings,
    pub user_symbols: Vec<UserSymbol>,
}

/// The file format of a saved drawing.
#[derive(Serialize, Deserialize)]
struct DrawingFile {
    format: String,
    version: u32,
    cols: usize,
    rows: usize,
    lines: Vec<String>,
}

/// A block of characters that follows the pointer until it is put down.
pub struct Floating {
    pub art: Art,
    /// Which cell of the art sits under the pointer.
    pub grab: (i32, i32),
    /// The drawing before the block was lifted (to put it back on Esc).
    pub restore: Option<Grid>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drag {
    None,
    /// Drawing a selection rectangle, a wire, a line or a box from this cell.
    From((i32, i32)),
    /// Moving the floating block.
    Moving,
    /// Pen or eraser stroke; the last cell.
    Stroke((i32, i32)),
}

/// A library component found on the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub sym: SymRef,
    pub dir: usize,
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    /// Number of visible characters (bigger matches win).
    pub ink: usize,
}

impl Placed {
    pub fn rect(&self) -> CellRect {
        CellRect { x0: self.x, y0: self.y, x1: self.x + self.w - 1, y1: self.y + self.h - 1 }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    RotateSelectionBack,
    RotateComponentAt((i32, i32), usize),
    SelectComponentAt((i32, i32)),
    New,
    NewConfirmed,
    Open,
    Save,
    SaveAs,
    ExportAscii,
    ExportSvg,
    ImportAscii,
    CopyAll,
    Copy,
    Cut,
    PasteInternal,
    Delete,
    SelectAll,
    Undo,
    Redo,
    ClearAll,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    RotateSelection,
    MirrorSelection,
    SaveAsComponent,
    ImportLibrary,
    ExportLibrary,
    RemoveUserSymbol(usize),
    InsertRow(i32),
    DeleteRow(i32),
    InsertCol(i32),
    DeleteCol(i32),
    ResizeCanvas,
    FitCanvas,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Modal {
    None,
    ConfirmNew,
    Ascii,
    About,
    Shortcuts,
}

pub struct AsciiCircuitApp {
    pub grid: Grid,
    pub undo: Vec<Grid>,
    pub redo: Vec<Grid>,
    pub settings: Settings,
    pub user_symbols: Vec<UserSymbol>,
    pub user_built: Vec<Symbol>,
    pub builtin: Vec<Symbol>,

    pub tool: Tool,
    pub symbol: SymRef,
    pub symbol_dir: usize,
    pub search: String,

    pub hover: Option<(i32, i32)>,
    pub drag: Drag,
    pub wire_horizontal_first: Option<bool>,
    pub selection: Option<CellRect>,
    pub floating: Option<Floating>,
    pub caret: Option<(i32, i32)>,
    pub caret_line_start: i32,
    pub caret_needs_checkpoint: bool,
    pub clipboard: Option<Art>,
    pub context_cell: Option<(i32, i32)>,
    /// The component under the right-click, if one was recognised.
    pub context_component: Option<Placed>,

    pub io: FileIo,
    pub file_name: Option<String>,
    pub dirty: bool,
    pub toast: Option<(String, f64)>,
    pub actions: Vec<Action>,
    pub modal: Modal,
    pub new_component_name: String,
    pub canvas_cols: usize,
    pub canvas_rows: usize,
    pub applied_theme: Option<bool>,
    pub scroll_to_origin: bool,
    /// Current scroll position of the drawing area and a pending pan.
    pub canvas_offset: egui::Vec2,
    pub pan_to: Option<egui::Vec2>,
    /// Phone layout: side panels slide in on demand.
    /// 0 = wide (both panels docked), 1 = medium (properties slide in), 2 = phone (both slide in).
    pub layout_tier: u8,
    pub drawer_left: bool,
    pub drawer_right: bool,
}

impl AsciiCircuitApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        crate::theme::install_fonts(&cc.egui_ctx);
        cc.egui_ctx.options_mut(|o| o.zoom_with_keyboard = false);

        let persisted: Option<Persisted> = cc.storage.and_then(|s| eframe::get_value(s, eframe::APP_KEY));
        let (grid, settings, user_symbols, fresh) = match persisted {
            Some(p) if p.grid.w > 0 && p.grid.h > 0 => (p.grid, p.settings, p.user_symbols, false),
            _ => (Grid::new(DEFAULT_COLS, DEFAULT_ROWS), Settings::default(), Vec::new(), true),
        };
        set_german(settings.german);
        let mut app = Self {
            canvas_cols: grid.w,
            canvas_rows: grid.h,
            grid,
            undo: Vec::new(),
            redo: Vec::new(),
            settings,
            user_built: Vec::new(),
            user_symbols,
            builtin: symbols::builtin(),
            tool: Tool::Select,
            symbol: SymRef::Builtin(0),
            symbol_dir: 0,
            search: String::new(),
            hover: None,
            drag: Drag::None,
            wire_horizontal_first: None,
            selection: None,
            floating: None,
            caret: None,
            caret_line_start: 0,
            caret_needs_checkpoint: false,
            clipboard: None,
            context_cell: None,
            context_component: None,
            io: FileIo::default(),
            file_name: None,
            dirty: false,
            toast: None,
            actions: Vec::new(),
            modal: Modal::None,
            new_component_name: String::new(),
            applied_theme: None,
            scroll_to_origin: false,
            canvas_offset: egui::Vec2::ZERO,
            pan_to: None,
            layout_tier: 0,
            drawer_left: false,
            drawer_right: false,
        };
        app.rebuild_user_symbols();
        if fresh {
            app.load_example();
        }
        app
    }

    /// Puts text on the clipboard so it stays aligned wherever it is pasted: as plain text
    /// and, on the desktop, also as a monospaced block for Word, Outlook, Teams and the like.
    /// With "code block" chosen, the plain text is wrapped in ``` for chats, forums and Markdown.
    fn copy_to_clipboard(&self, ctx: &egui::Context, text: &str) {
        let text = if self.settings.protect_indent { crate::export::protect_indent(text) } else { text.to_string() };
        let plain = if self.settings.copy_fenced { format!("```\n{text}\n```") } else { text.clone() };
        crate::io::copy_text_block(ctx, &plain, &text);
    }

    /// The drawing as text, with Unicode lines if chosen.
    pub fn output_text(&self) -> String {
        let text = self.grid.to_ascii();
        if self.settings.unicode_lines {
            crate::export::to_unicode(&text)
        } else {
            text
        }
    }

    pub fn theme(&self) -> Theme {
        Theme::get(self.settings.dark)
    }

    pub fn rebuild_user_symbols(&mut self) {
        self.user_built = self.user_symbols.iter().enumerate().map(|(i, u)| u.to_symbol(i)).collect();
    }

    pub fn symbol_ref(&self, r: SymRef) -> Option<&Symbol> {
        match r {
            SymRef::Builtin(i) => self.builtin.get(i),
            SymRef::User(i) => self.user_built.get(i),
        }
    }

    pub fn current_art(&self) -> Option<Art> {
        self.symbol_ref(self.symbol).map(|s| s.variants[self.symbol_dir % 4].clone())
    }

    /// A small sample circuit so the first start isn't empty.
    fn load_example(&mut self) {
        let example = [
            "      .-------------------o-------------o-----o +9V",
            "      |                   |             |",
            "     .-.                 .-.           .-.",
            "     | | 10k             | | 1k        | | 470",
            "     | |                 | |           | |",
            "     '-'                 '-'           '-'",
            "      |                   |             |",
            "      o--------.          o              |",
            "      |        |        |/              v //",
            "     .-.       '--------|              ---",
            "     | | 4k7            |\\              |",
            "     | |                  v             |",
            "     '-'                  |             |",
            "      |                   |             |",
            "      '-------------------o-------------o-----o GND",
            "                          |",
            "                        -----",
            "                         ---",
            "                          -",
        ];
        let art = Art::from_lines(&example);
        for y in 0..art.h {
            for x in 0..art.w {
                self.grid.set(x as i32 + 4, y as i32 + 3, art.get(x, y));
            }
        }
    }

    // ------------------------------------------------------------------ editing

    pub fn checkpoint(&mut self) {
        self.undo.push(self.grid.clone());
        if self.undo.len() > UNDO_LIMIT {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.dirty = true;
    }

    fn undo(&mut self) {
        self.cancel_floating();
        if let Some(prev) = self.undo.pop() {
            self.redo.push(std::mem::replace(&mut self.grid, prev));
            self.after_grid_swap();
        }
    }

    fn redo(&mut self) {
        self.cancel_floating();
        if let Some(next) = self.redo.pop() {
            self.undo.push(std::mem::replace(&mut self.grid, next));
            self.after_grid_swap();
        }
    }

    fn after_grid_swap(&mut self) {
        self.canvas_cols = self.grid.w;
        self.canvas_rows = self.grid.h;
        self.dirty = true;
        if let Some(sel) = self.selection {
            if !self.grid.in_bounds(sel.x0, sel.y0) {
                self.selection = None;
            }
        }
    }

    pub fn cancel_floating(&mut self) {
        if let Some(f) = self.floating.take() {
            if let Some(restore) = f.restore {
                self.grid = restore;
                // The lift was recorded as a checkpoint; drop it again.
                self.undo.pop();
            }
        }
        if self.drag == Drag::Moving {
            self.drag = Drag::None;
        }
    }

    pub fn set_tool(&mut self, tool: Tool) {
        if self.floating.is_some() {
            self.cancel_floating();
        }
        self.tool = tool;
        self.caret = None;
        self.drag = Drag::None;
        if tool != Tool::Select {
            self.selection = None;
        }
    }

    pub fn toast(&mut self, ctx: &egui::Context, text: impl Into<String>) {
        self.toast = Some((text.into(), ctx.input(|i| i.time)));
    }

    fn selection_art(&self) -> Option<Art> {
        self.selection.map(|r| self.grid.extract(r))
    }

    pub fn start_paste(&mut self, art: Art) {
        if art.is_blank() {
            return;
        }
        self.cancel_floating();
        self.tool = Tool::Select;
        self.caret = None;
        self.selection = None;
        self.floating = Some(Floating { art, grab: (0, 0), restore: None });
    }

    pub fn put_floating(&mut self, cell: (i32, i32)) {
        if let Some(f) = self.floating.take() {
            let x = cell.0 - f.grab.0;
            let y = cell.1 - f.grab.1;
            if f.restore.is_none() {
                self.checkpoint();
            }
            self.grid.stamp(&f.art, x, y);
            self.selection = Some(CellRect { x0: x, y0: y, x1: x + f.art.w as i32 - 1, y1: y + f.art.h as i32 - 1 });
            self.dirty = true;
        }
    }

    pub fn lift_selection(&mut self, grab_cell: (i32, i32)) {
        if let Some(sel) = self.selection {
            let before = self.grid.clone();
            self.checkpoint();
            let art = self.grid.extract(sel);
            self.grid.clear_rect(sel);
            self.floating = Some(Floating { art, grab: (grab_cell.0 - sel.x0, grab_cell.1 - sel.y0), restore: Some(before) });
        }
    }

    fn nudge_selection(&mut self, dx: i32, dy: i32) {
        if let Some(sel) = self.selection {
            self.checkpoint();
            let art = self.grid.extract(sel);
            self.grid.clear_rect(sel);
            self.grid.stamp(&art, sel.x0 + dx, sel.y0 + dy);
            self.selection = Some(sel.translate(dx, dy));
        }
    }

    /// Every component in the library: built-in and the person's own.
    fn all_symbols(&self) -> impl Iterator<Item = (SymRef, &Symbol)> {
        let builtin = self.builtin.iter().enumerate().map(|(i, s)| (SymRef::Builtin(i), s));
        let user = self.user_built.iter().enumerate().map(|(i, s)| (SymRef::User(i), s));
        builtin.chain(user)
    }

    /// Whether `art` is drawn on the grid with its top-left corner at (x, y).
    fn drawn_at(&self, art: &Art, spans: &[Option<(usize, usize)>], x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x + art.w as i32 > self.grid.w as i32 || y + art.h as i32 > self.grid.h as i32 {
            return false;
        }
        spans.iter().enumerate().all(|(ay, span)| match span {
            Some((a, b)) => (*a..=*b).all(|ax| self.grid.get(x + ax as i32, y + ay as i32) == art.get(ax, ay)),
            None => true,
        })
    }

    /// Finds a library component drawn on the grid that covers `cell`
    /// (the largest one if several fit). Components that look the same in every
    /// direction, and tiny ones like a junction dot, are left out.
    pub fn component_at(&self, cell: (i32, i32)) -> Option<Placed> {
        let mut best: Option<Placed> = None;
        for (r, s) in self.all_symbols() {
            if s.variants.iter().all(|v| v == &s.variants[0]) {
                continue;
            }
            for (dir, art) in s.variants.iter().enumerate() {
                let ink = art.cells.iter().filter(|c| **c != ' ').count();
                if ink < 3 || best.map(|b| b.ink >= ink).unwrap_or(false) {
                    continue;
                }
                let spans = art.row_spans();
                'search: for (oy, span) in spans.iter().enumerate() {
                    let Some((a, b)) = *span else { continue };
                    for ox in a..=b {
                        let (x, y) = (cell.0 - ox as i32, cell.1 - oy as i32);
                        if self.drawn_at(art, &spans, x, y) {
                            best = Some(Placed { sym: r, dir, x, y, w: art.w as i32, h: art.h as i32, ink });
                            break 'search;
                        }
                    }
                }
            }
        }
        best
    }

    /// The largest component lying completely inside `rect`.
    fn component_in(&self, rect: CellRect) -> Option<Placed> {
        let mut best: Option<Placed> = None;
        let mut looked = 0;
        for y in rect.y0..=rect.y1 {
            for x in rect.x0..=rect.x1 {
                if self.grid.get(x, y) == ' ' || looked > 400 {
                    continue;
                }
                looked += 1;
                if let Some(p) = self.component_at((x, y)) {
                    let r = p.rect();
                    let inside = r.x0 >= rect.x0 && r.y0 >= rect.y0 && r.x1 <= rect.x1 && r.y1 <= rect.y1;
                    if inside && best.map(|b| p.ink > b.ink).unwrap_or(true) {
                        best = Some(p);
                    }
                }
            }
        }
        best
    }

    /// Turns a placed component by `step` quarter turns clockwise (3 = one turn back),
    /// using its own drawing for the new direction, around its centre.
    pub fn rotate_component(&mut self, p: Placed, step: usize) -> Option<Placed> {
        let sym = self.symbol_ref(p.sym)?.clone();
        let old = &sym.variants[p.dir];
        let nd = (p.dir + step) % 4;
        let new = &sym.variants[nd];
        self.checkpoint();
        for (ay, span) in old.row_spans().iter().enumerate() {
            if let Some((a, b)) = span {
                for ax in *a..=*b {
                    self.grid.set(p.x + ax as i32, p.y + ay as i32, ' ');
                }
            }
        }
        let cx = p.x + (old.w as i32 - 1) / 2;
        let cy = p.y + (old.h as i32 - 1) / 2;
        let nx = (cx - (new.w as i32 - 1) / 2).clamp(0, (self.grid.w as i32 - new.w as i32).max(0));
        let ny = (cy - (new.h as i32 - 1) / 2).clamp(0, (self.grid.h as i32 - new.h as i32).max(0));
        self.grid.stamp(new, nx, ny);
        Some(Placed { sym: p.sym, dir: nd, x: nx, y: ny, w: new.w as i32, h: new.h as i32, ink: p.ink })
    }

    /// Turns the selection: a component inside it is turned with its own drawing,
    /// anything else is turned character by character.
    fn rotate_selection(&mut self, ctx: &egui::Context, step: usize) {
        if let Some(f) = self.floating.as_mut() {
            f.art = if step == 1 { f.art.rotate_cw() } else { f.art.rotate_ccw() };
            f.grab = (0, 0);
            return;
        }
        let Some(sel) = self.selection else {
            match self.hover {
                Some(c) => self.rotate_component_at(ctx, c, step),
                None => self.toast(ctx, tr("Bauteil auswählen oder mit der Maus darauf zeigen und R drücken", "Select a component or point at it and press R")),
            }
            return;
        };
        if let Some(p) = self.component_in(sel) {
            if let Some(np) = self.rotate_component(p, step) {
                self.selection = Some(np.rect());
            }
        } else if step == 1 {
            self.transform_selection(|a| a.rotate_cw());
        } else {
            self.transform_selection(|a| a.rotate_ccw());
        }
    }

    fn rotate_component_at(&mut self, ctx: &egui::Context, cell: (i32, i32), step: usize) {
        match self.component_at(cell) {
            Some(p) => {
                if let Some(np) = self.rotate_component(p, step) {
                    if self.tool == Tool::Select {
                        self.selection = Some(np.rect());
                    }
                }
            }
            None => self.toast(
                ctx,
                tr("Hier ist kein Bauteil aus der Bibliothek erkannt. Bereich auswählen und drehen.", "No library component found here. Select the area and turn it."),
            ),
        }
    }

    /// What a click selects when there is no component: a word (label) or a straight
    /// piece of wire with its corners, else just that one character. None on empty cells.
    pub fn piece_at(&self, (x, y): (i32, i32)) -> Option<CellRect> {
        let g = &self.grid;
        let c = g.get(x, y);
        if c == ' ' {
            return None;
        }
        let corner = |ch: char| matches!(ch, '.' | '\'' | '+' | 'o');
        let word = |ch: char| ch.is_alphanumeric() || matches!(ch, 'µ' | 'Ω' | '°' | '%' | ',' | '.' | '+' | '/');
        let (mut x0, mut x1, mut y0, mut y1) = (x, x, y, y);
        if c == '-' || c == '=' {
            while g.get(x0 - 1, y) == c {
                x0 -= 1;
            }
            while g.get(x1 + 1, y) == c {
                x1 += 1;
            }
            if corner(g.get(x0 - 1, y)) {
                x0 -= 1;
            }
            if corner(g.get(x1 + 1, y)) {
                x1 += 1;
            }
        } else if c == '|' {
            while g.get(x, y0 - 1) == '|' {
                y0 -= 1;
            }
            while g.get(x, y1 + 1) == '|' {
                y1 += 1;
            }
            if corner(g.get(x, y0 - 1)) {
                y0 -= 1;
            }
            if corner(g.get(x, y1 + 1)) {
                y1 += 1;
            }
        } else if c.is_alphanumeric() {
            while word(g.get(x0 - 1, y)) {
                x0 -= 1;
            }
            while word(g.get(x1 + 1, y)) {
                x1 += 1;
            }
        }
        Some(CellRect { x0, y0, x1, y1 })
    }

    fn transform_selection(&mut self, f: impl Fn(&Art) -> Art) {
        if let Some(sel) = self.selection {
            self.checkpoint();
            let art = f(&self.grid.extract(sel));
            self.grid.clear_rect(sel);
            self.grid.stamp(&art, sel.x0, sel.y0);
            self.selection = Some(CellRect { x0: sel.x0, y0: sel.y0, x1: sel.x0 + art.w as i32 - 1, y1: sel.y0 + art.h as i32 - 1 });
        }
    }

    fn caret_checkpoint(&mut self) {
        if self.caret_needs_checkpoint {
            self.checkpoint();
            self.caret_needs_checkpoint = false;
        }
    }

    fn type_text(&mut self, s: &str) {
        let Some((mut x, y)) = self.caret else { return };
        self.caret_checkpoint();
        for c in s.chars().filter(|c| *c != '\n' && *c != '\r') {
            self.grid.set(x, y, c);
            x += 1;
        }
        self.caret = Some((x.min(self.grid.w as i32 - 1), y));
        self.dirty = true;
    }

    /// Pen or eraser: walk the cells between the last and the current position.
    pub fn paint_stroke(&mut self, a: (i32, i32), b: (i32, i32)) {
        let pen = self.settings.pen_char.chars().next().unwrap_or('*');
        let size = self.settings.eraser_size.max(1);
        let tool = self.tool;
        let (mut x, mut y) = a;
        let dx = (b.0 - a.0).abs();
        let dy = -(b.1 - a.1).abs();
        let sx = if a.0 < b.0 { 1 } else { -1 };
        let sy = if a.1 < b.1 { 1 } else { -1 };
        let mut err = dx + dy;
        loop {
            if tool == Tool::Pen {
                self.grid.set(x, y, pen);
            } else {
                let half = (size - 1) / 2;
                for ey in 0..size {
                    for ex in 0..size {
                        self.grid.set(x - half + ex, y - half + ey, ' ');
                    }
                }
            }
            if x == b.0 && y == b.1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
        self.dirty = true;
    }

    /// The drawing with the wire, line or box from `a` to `b` added.
    pub fn preview_for(&self, a: (i32, i32), b: (i32, i32), shift: bool) -> Grid {
        let mut g = self.grid.clone();
        match self.tool {
            Tool::Wire => {
                let hf = self.wire_horizontal_first.unwrap_or(true) ^ shift;
                crate::draw::wire(&mut g, a, b, hf, &self.settings.wire);
            }
            Tool::Line => crate::draw::line(&mut g, a, b),
            Tool::Box => crate::draw::rect(&mut g, a, b, self.settings.box_corner),
            _ => {}
        }
        g
    }

    // ------------------------------------------------------------------ files

    fn drawing_json(&self) -> String {
        let file = DrawingFile { format: "ascii-circuit".into(), version: 1, cols: self.grid.w, rows: self.grid.h, lines: self.grid.rows() };
        serde_json::to_string_pretty(&file).unwrap_or_default()
    }

    fn load_drawing(&mut self, ctx: &egui::Context, loaded: Loaded) {
        let text = loaded.text;
        let grid = match serde_json::from_str::<DrawingFile>(&text) {
            Ok(f) => {
                let art = Art::from_lines(&f.lines);
                let mut g = Grid::new(f.cols.max(art.w).max(8), f.rows.max(art.h).max(4));
                for y in 0..art.h {
                    for x in 0..art.w {
                        g.set(x as i32, y as i32, art.get(x, y));
                    }
                }
                g
            }
            Err(_) => {
                let art = Art::from_text(&text);
                let mut g = Grid::new((art.w + 20).max(DEFAULT_COLS), (art.h + 10).max(DEFAULT_ROWS));
                for y in 0..art.h {
                    for x in 0..art.w {
                        g.set(x as i32 + 2, y as i32 + 1, art.get(x, y));
                    }
                }
                g
            }
        };
        self.checkpoint();
        self.grid = grid;
        self.canvas_cols = self.grid.w;
        self.canvas_rows = self.grid.h;
        self.selection = None;
        self.floating = None;
        self.caret = None;
        self.dirty = false;
        self.file_name = Some(loaded.name.clone());
        self.scroll_to_origin = true;
        self.toast(ctx, format!("{} {}", tr("Geöffnet:", "Opened:"), loaded.name));
    }

    fn load_library(&mut self, ctx: &egui::Context, loaded: Loaded) {
        let list: Option<Vec<UserSymbol>> = serde_json::from_str::<LibraryFile>(&loaded.text)
            .map(|l| l.components)
            .ok()
            .or_else(|| serde_json::from_str::<Vec<UserSymbol>>(&loaded.text).ok());
        match list {
            Some(list) if !list.is_empty() => {
                let n = list.len();
                self.user_symbols.extend(list);
                self.rebuild_user_symbols();
                self.toast(ctx, format!("{n} {}", tr("Bauteile importiert", "components imported")));
            }
            _ => self.toast(ctx, tr("Keine Bauteile in dieser Datei gefunden", "No components found in this file")),
        }
    }

    pub fn handle_loaded(&mut self, ctx: &egui::Context, result: Result<Loaded, String>) {
        match result {
            Ok(l) => match l.purpose {
                Purpose::OpenDrawing => self.load_drawing(ctx, l),
                Purpose::ImportAscii => self.start_paste(Art::from_text(&l.text)),
                Purpose::Library => self.load_library(ctx, l),
            },
            Err(e) => self.toast(ctx, format!("{} {e}", tr("Fehler:", "Error:"))),
        }
    }

    fn suggested_name(&self, ext: &str) -> String {
        let base = self
            .file_name
            .as_deref()
            .map(|n| n.trim_end_matches(".json").trim_end_matches(".aac").trim_end_matches(".txt").to_string())
            .unwrap_or_else(|| tr("schaltung", "circuit").to_string());
        format!("{base}.{ext}")
    }

    fn report_save(&mut self, ctx: &egui::Context, result: Result<Option<String>, String>, done: &str) -> bool {
        match result {
            Ok(Some(n)) => {
                self.toast(ctx, format!("{done} {n}"));
                true
            }
            Ok(None) => false,
            Err(e) => {
                self.toast(ctx, format!("{} {e}", tr("Fehler:", "Error:")));
                false
            }
        }
    }

    // ------------------------------------------------------------------ actions

    pub fn run_actions(&mut self, ctx: &egui::Context) {
        let actions = std::mem::take(&mut self.actions);
        for a in actions {
            self.run(ctx, a);
        }
    }

    fn run(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::New => {
                if self.dirty && !self.grid.is_empty() {
                    self.modal = Modal::ConfirmNew;
                } else {
                    self.run(ctx, Action::NewConfirmed);
                }
            }
            Action::NewConfirmed => {
                self.checkpoint();
                self.grid = Grid::new(DEFAULT_COLS, DEFAULT_ROWS);
                self.canvas_cols = DEFAULT_COLS;
                self.canvas_rows = DEFAULT_ROWS;
                self.selection = None;
                self.floating = None;
                self.caret = None;
                self.file_name = None;
                self.io.forget();
                self.dirty = false;
                self.modal = Modal::None;
            }
            Action::Open => {
                if let Some(r) = self.io.open(Purpose::OpenDrawing, ctx) {
                    self.handle_loaded(ctx, r);
                }
            }
            Action::ImportAscii => {
                if let Some(r) = self.io.open(Purpose::ImportAscii, ctx) {
                    self.handle_loaded(ctx, r);
                }
            }
            Action::ImportLibrary => {
                if let Some(r) = self.io.open(Purpose::Library, ctx) {
                    self.handle_loaded(ctx, r);
                }
            }
            Action::Save | Action::SaveAs => {
                let json = self.drawing_json();
                let name = self.suggested_name("json");
                let result = if action == Action::Save { self.io.save(&name, &io::DRAWING, &json) } else { self.io.save_as(&name, &io::DRAWING, &json, true) };
                if let Ok(Some(n)) = &result {
                    self.file_name = Some(n.clone());
                    self.dirty = false;
                }
                self.report_save(ctx, result, tr("Gespeichert:", "Saved:"));
            }
            Action::ExportSvg => {
                let text = self.output_text();
                if text.is_empty() {
                    self.toast(ctx, tr("Die Zeichnung ist leer", "The drawing is empty"));
                } else {
                    let svg = crate::export::to_svg(&text, self.settings.dark);
                    let name = self.suggested_name("svg");
                    let result = self.io.save_as(&name, &io::SVG, &svg, false);
                    self.report_save(ctx, result, tr("Bild gespeichert:", "Image saved:"));
                }
            }
            Action::ExportAscii => {
                let text = self.output_text() + "\n";
                // Windows programs expect CR LF line ends.
                let text = if cfg!(windows) { text.replace('\n', "\r\n") } else { text };
                let name = self.suggested_name("txt");
                let result = self.io.save_as(&name, &io::TEXT, &text, false);
                self.report_save(ctx, result, tr("ASCII gespeichert:", "ASCII saved:"));
            }
            Action::ExportLibrary => {
                let lib = LibraryFile { format: "ascii-circuit-library".into(), components: self.user_symbols.clone() };
                let json = serde_json::to_string_pretty(&lib).unwrap_or_default();
                let result = self.io.save_as(tr("meine-bauteile.json", "my-components.json"), &io::LIBRARY, &json, false);
                self.report_save(ctx, result, tr("Bibliothek gespeichert:", "Library saved:"));
            }
            Action::CopyAll => {
                let text = self.output_text();
                if text.is_empty() {
                    self.toast(ctx, tr("Die Zeichnung ist leer", "The drawing is empty"));
                } else {
                    self.copy_to_clipboard(ctx, &text);
                    self.toast(ctx, tr("Ganze Zeichnung als ASCII kopiert", "Whole drawing copied as ASCII"));
                }
            }
            Action::Copy | Action::Cut => {
                if let Some(art) = self.selection_art() {
                    let text = art.to_text();
                    let text = if self.settings.unicode_lines { crate::export::to_unicode(&text) } else { text };
                    self.copy_to_clipboard(ctx, &text);
                    self.clipboard = Some(art);
                    if action == Action::Cut {
                        self.run(ctx, Action::Delete);
                        self.toast(ctx, tr("Ausgeschnitten", "Cut"));
                    } else {
                        self.toast(ctx, tr("Auswahl kopiert", "Selection copied"));
                    }
                } else if action == Action::Copy {
                    self.run(ctx, Action::CopyAll);
                }
            }
            Action::PasteInternal => {
                if let Some(art) = self.clipboard.clone() {
                    self.start_paste(art);
                } else {
                    self.toast(ctx, tr("Mit Strg/⌘+V aus der Zwischenablage einfügen", "Use Ctrl/⌘+V to paste from the clipboard"));
                }
            }
            Action::Delete => {
                if let Some(sel) = self.selection {
                    self.checkpoint();
                    self.grid.clear_rect(sel);
                    self.selection = None;
                }
            }
            Action::SelectAll => {
                self.set_tool(Tool::Select);
                self.selection = Some(self.grid.used_rect().unwrap_or(self.grid.full_rect()));
            }
            Action::Undo => self.undo(),
            Action::Redo => self.redo(),
            Action::ClearAll => {
                self.checkpoint();
                self.grid.clear();
                self.selection = None;
            }
            Action::ZoomIn => self.settings.zoom = (self.settings.zoom * 1.15).min(3.0),
            Action::ZoomOut => self.settings.zoom = (self.settings.zoom / 1.15).max(0.5),
            Action::ZoomReset => self.settings.zoom = 1.0,
            Action::RotateSelection => self.rotate_selection(ctx, 1),
            Action::RotateSelectionBack => self.rotate_selection(ctx, 3),
            Action::RotateComponentAt(cell, step) => self.rotate_component_at(ctx, cell, step),
            Action::SelectComponentAt(cell) => {
                if let Some(p) = self.component_at(cell) {
                    self.set_tool(Tool::Select);
                    self.selection = Some(p.rect());
                }
            }
            Action::MirrorSelection => {
                if let Some(f) = self.floating.as_mut() {
                    f.art = f.art.mirror_h();
                } else {
                    self.transform_selection(|a| a.mirror_h());
                }
            }
            Action::SaveAsComponent => {
                if let Some(art) = self.selection_art() {
                    // Cut away empty margins.
                    let mut g = Grid::new(art.w, art.h);
                    g.stamp(&art, 0, 0);
                    let art = g.used_rect().map(|r| g.extract(r)).unwrap_or(art);
                    let name = if self.new_component_name.trim().is_empty() {
                        format!("{} {}", tr("Bauteil", "Component"), self.user_symbols.len() + 1)
                    } else {
                        self.new_component_name.trim().to_string()
                    };
                    self.user_symbols.push(UserSymbol::from_art(&name, &art));
                    self.rebuild_user_symbols();
                    self.new_component_name.clear();
                    self.toast(ctx, format!("{} „{name}“", tr("Gespeichert unter Eigene Bauteile:", "Saved to My components:")));
                }
            }
            Action::RemoveUserSymbol(i) => {
                if i < self.user_symbols.len() {
                    self.user_symbols.remove(i);
                    self.rebuild_user_symbols();
                    if matches!(self.symbol, SymRef::User(_)) {
                        self.symbol = SymRef::Builtin(0);
                    }
                }
            }
            Action::InsertRow(y) => {
                self.checkpoint();
                self.grid.insert_row(y);
            }
            Action::DeleteRow(y) => {
                self.checkpoint();
                self.grid.delete_row(y);
            }
            Action::InsertCol(x) => {
                self.checkpoint();
                self.grid.insert_col(x);
            }
            Action::DeleteCol(x) => {
                self.checkpoint();
                self.grid.delete_col(x);
            }
            Action::ResizeCanvas => {
                if self.canvas_cols != self.grid.w || self.canvas_rows != self.grid.h {
                    self.checkpoint();
                    self.grid.resize(self.canvas_cols, self.canvas_rows);
                    self.canvas_cols = self.grid.w;
                    self.canvas_rows = self.grid.h;
                    self.selection = None;
                }
            }
            Action::FitCanvas => {
                if let Some(r) = self.grid.used_rect() {
                    self.canvas_cols = (r.x1 as usize + 11).max(20);
                    self.canvas_rows = (r.y1 as usize + 6).max(10);
                    self.run(ctx, Action::ResizeCanvas);
                }
            }
        }
    }

    // ------------------------------------------------------------------ keyboard

    pub fn handle_keyboard(&mut self, ctx: &egui::Context) {
        if ctx.egui_wants_keyboard_input() || self.modal != Modal::None {
            return;
        }
        let events = ctx.input(|i| i.events.clone());
        for event in events {
            match event {
                Event::Copy => self.actions.push(Action::Copy),
                Event::Cut => self.actions.push(Action::Cut),
                Event::Paste(text) => {
                    if self.caret.is_some() && !text.contains('\n') {
                        self.type_text(&text);
                    } else {
                        self.start_paste(Art::from_text(&text));
                    }
                }
                Event::Text(text) => {
                    if self.caret.is_some() {
                        self.type_text(&text);
                    }
                }
                Event::Key { key, pressed: true, modifiers, .. } => self.on_key(key, modifiers),
                _ => {}
            }
        }
    }

    fn on_key(&mut self, key: Key, m: Modifiers) {
        if m.command {
            match key {
                Key::Z if m.shift => self.actions.push(Action::Redo),
                Key::Z => self.actions.push(Action::Undo),
                Key::Y => self.actions.push(Action::Redo),
                Key::S if m.shift => self.actions.push(Action::SaveAs),
                Key::S => self.actions.push(Action::Save),
                Key::O => self.actions.push(Action::Open),
                Key::N => self.actions.push(Action::New),
                Key::E => self.actions.push(Action::ExportAscii),
                Key::A => self.actions.push(Action::SelectAll),
                Key::Plus | Key::Equals => self.actions.push(Action::ZoomIn),
                Key::Minus => self.actions.push(Action::ZoomOut),
                Key::Num0 => self.actions.push(Action::ZoomReset),
                _ => {}
            }
            return;
        }

        // Typing text.
        if let Some((x, y)) = self.caret {
            match key {
                Key::Escape => self.caret = None,
                Key::Enter => self.caret = Some((self.caret_line_start, (y + 1).min(self.grid.h as i32 - 1))),
                Key::Backspace => {
                    if x > 0 {
                        self.caret_checkpoint();
                        self.grid.set(x - 1, y, ' ');
                        self.caret = Some((x - 1, y));
                    }
                }
                Key::Delete => {
                    self.caret_checkpoint();
                    self.grid.set(x, y, ' ');
                }
                Key::ArrowLeft => self.caret = Some(((x - 1).max(0), y)),
                Key::ArrowRight => self.caret = Some(((x + 1).min(self.grid.w as i32 - 1), y)),
                Key::ArrowUp => self.caret = Some((x, (y - 1).max(0))),
                Key::ArrowDown => self.caret = Some((x, (y + 1).min(self.grid.h as i32 - 1))),
                _ => {}
            }
            return;
        }

        match key {
            Key::Escape => {
                if self.floating.is_some() {
                    self.cancel_floating();
                } else if self.selection.is_some() {
                    self.selection = None;
                } else {
                    self.set_tool(Tool::Select);
                }
                self.drag = Drag::None;
            }
            Key::Delete | Key::Backspace => self.actions.push(Action::Delete),
            Key::R => {
                if self.tool == Tool::Component && self.floating.is_none() {
                    self.symbol_dir = (self.symbol_dir + if m.shift { 3 } else { 1 }) % 4;
                } else if m.shift {
                    self.actions.push(Action::RotateSelectionBack);
                } else {
                    self.actions.push(Action::RotateSelection);
                }
            }
            Key::M => self.actions.push(Action::MirrorSelection),
            Key::ArrowLeft if self.selection.is_some() => self.nudge_selection(-1, 0),
            Key::ArrowRight if self.selection.is_some() => self.nudge_selection(1, 0),
            Key::ArrowUp if self.selection.is_some() => self.nudge_selection(0, -1),
            Key::ArrowDown if self.selection.is_some() => self.nudge_selection(0, 1),
            Key::V => self.set_tool(Tool::Select),
            Key::C => self.set_tool(Tool::Component),
            Key::W => self.set_tool(Tool::Wire),
            Key::L => self.set_tool(Tool::Line),
            Key::B => self.set_tool(Tool::Box),
            Key::T => self.set_tool(Tool::Text),
            Key::P => self.set_tool(Tool::Pen),
            Key::E => self.set_tool(Tool::Eraser),
            Key::G => self.settings.show_grid = !self.settings.show_grid,
            _ => {}
        }
    }
}

impl eframe::App for AsciiCircuitApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.frame(ui);
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let p = Persisted { grid: self.grid.clone(), settings: self.settings.clone(), user_symbols: self.user_symbols.clone() };
        eframe::set_value(storage, eframe::APP_KEY, &p);
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.theme().bg.to_normalized_gamma_f32()
    }
}
