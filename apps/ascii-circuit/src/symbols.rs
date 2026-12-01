//! The component library: every symbol in four directions (E, S, W, N).
//!
//! The drawings are our own. Each symbol gives a horizontal drawing (pins left and right, "E")
//! and, where a turned drawing would look poor, a vertical one ("S"). The two other directions
//! are derived by turning those by 180 degrees, unless the symbol is symmetric.

use crate::grid::Art;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Category {
    Passive,
    Semiconductor,
    Source,
    Switch,
    Logic,
    Other,
    User,
}

impl Category {
    pub const ALL: [Category; 7] = [
        Category::Passive,
        Category::Semiconductor,
        Category::Source,
        Category::Switch,
        Category::Logic,
        Category::Other,
        Category::User,
    ];

    pub fn label(&self) -> &'static str {
        use crate::i18n::tr;
        match self {
            Category::Passive => tr("Passive Bauteile", "Passive parts"),
            Category::Semiconductor => tr("Halbleiter", "Semiconductors"),
            Category::Source => tr("Quellen & Masse", "Sources & ground"),
            Category::Switch => tr("Schalter", "Switches"),
            Category::Logic => tr("Logik & ICs", "Logic & ICs"),
            Category::Other => tr("Sonstiges", "Other"),
            Category::User => tr("Eigene Bauteile", "My components"),
        }
    }
}

/// Directions in the order they cycle when turning: E, S, W, N.
pub const DIRS: [&str; 4] = ["E", "S", "W", "N"];

#[derive(Clone, Debug)]
pub struct Symbol {
    #[allow(dead_code)]
    pub id: String,
    pub name_de: String,
    pub name_en: String,
    pub category: Category,
    /// E, S, W, N
    pub variants: [Art; 4],
    /// Which direction is shown first.
    pub default_dir: usize,
}

impl Symbol {
    pub fn name(&self) -> &str {
        if crate::i18n::is_german() {
            &self.name_de
        } else {
            &self.name_en
        }
    }
}

/// How the four directions of a symbol are made.
enum Turn {
    /// Turn E and S by 180 degrees for W and N.
    Rotate,
    /// Looks the same turned by 180 degrees: W = E, N = S.
    Symmetric,
    /// Only one drawing; all directions look the same (e.g. an IC with numbered pins).
    Fixed,
}

struct Def {
    id: &'static str,
    de: &'static str,
    en: &'static str,
    cat: Category,
    e: Option<&'static [&'static str]>,
    s: Option<&'static [&'static str]>,
    w: Option<&'static [&'static str]>,
    n: Option<&'static [&'static str]>,
    turn: Turn,
    default_dir: usize,
}

const fn def(id: &'static str, de: &'static str, en: &'static str, cat: Category) -> Def {
    Def { id, de, en, cat, e: None, s: None, w: None, n: None, turn: Turn::Rotate, default_dir: 0 }
}

impl Def {
    const fn e(mut self, a: &'static [&'static str]) -> Self {
        self.e = Some(a);
        self
    }
    const fn s(mut self, a: &'static [&'static str]) -> Self {
        self.s = Some(a);
        self
    }
    const fn w(mut self, a: &'static [&'static str]) -> Self {
        self.w = Some(a);
        self
    }
    const fn n(mut self, a: &'static [&'static str]) -> Self {
        self.n = Some(a);
        self
    }
    const fn sym(mut self) -> Self {
        self.turn = Turn::Symmetric;
        self
    }
    const fn fixed(mut self) -> Self {
        self.turn = Turn::Fixed;
        self
    }
    const fn start(mut self, dir: usize) -> Self {
        self.default_dir = dir;
        self
    }

    fn build(&self) -> Symbol {
        let e = self.e.map(Art::from_lines);
        let s = self.s.map(Art::from_lines);
        let (e, s) = match (e, s) {
            (Some(e), Some(s)) => (e, s),
            (Some(e), None) => {
                let s = if matches!(self.turn, Turn::Fixed) { e.clone() } else { e.rotate_cw() };
                (e, s)
            }
            (None, Some(s)) => {
                let e = if matches!(self.turn, Turn::Fixed) { s.clone() } else { s.rotate_ccw() };
                (e, s)
            }
            (None, None) => (Art::from_lines(&["?"]), Art::from_lines(&["?"])),
        };
        let (w, n) = match self.turn {
            Turn::Rotate => (e.rotate_180(), s.rotate_180()),
            Turn::Symmetric => (e.clone(), s.clone()),
            Turn::Fixed => (e.clone(), e.clone()),
        };
        let w = self.w.map(Art::from_lines).unwrap_or(w);
        let n = self.n.map(Art::from_lines).unwrap_or(n);
        Symbol {
            id: self.id.to_string(),
            name_de: self.de.to_string(),
            name_en: self.en.to_string(),
            category: self.cat,
            variants: [e, s, w, n],
            default_dir: self.default_dir,
        }
    }
}

use Category::*;

const DEFS: &[Def] = &[
    // ---------------------------------------------------------------- passive
    def("resistor", "Widerstand", "Resistor", Passive)
        .e(&["  ___  ", "-|___|-"])
        .s(&[" | ", ".-.", "| |", "| |", "'-'", " | "])
        .sym(),
    def("pot", "Potentiometer", "Potentiometer", Passive)
        .e(&["   |   ", "  _v_  ", "-|___|-"])
        .w(&["  ___  ", "-|_^_|-", "   |   "])
        .s(&["  |   ", " .-.  ", " | |<-", " | |  ", " '-'  ", "  |   "])
        .n(&["   |  ", "  .-. ", "->| | ", "  | | ", "  '-' ", "   |  "]),
    def("capacitor", "Kondensator", "Capacitor", Passive)
        .e(&["-||-"])
        .s(&[" | ", "---", "---", " | "])
        .sym(),
    def("elko", "Elektrolytkondensator", "Electrolytic capacitor", Passive)
        .e(&[" +   ", "-|(-"])
        .w(&["  + ", "-)|-"])
        // The curved (negative) plate bows towards the straight (+) plate, like the "(" in E.
        .s(&[" |  ", "---+", "/-\\ ", " |  "])
        .n(&[" |  ", "\\_/ ", "---+", " |  "]),
    def("inductor", "Spule", "Inductor", Passive)
        .e(&["-))))-"])
        .s(&[" | ", " ) ", " ) ", " ) ", " | "]),
    def("inductor_core", "Spule mit Kern", "Inductor with core", Passive)
        .e(&[" ===== ", "-))))-"])
        .s(&[" |  ", " )||", " )||", " )||", " |  "]),
    def("transformer", "Transformator", "Transformer", Passive)
        .e(&["-.   .-", "  )|(  ", "  )|(  ", "  )|(  ", "-'   '-"])
        .s(&["|     |", "'-^^^-'", " ----- ", ".-vvv-.", "|     |"])
        .sym(),
    def("crystal", "Quarz", "Crystal", Passive)
        .e(&["-|[]|-"])
        .s(&[" | ", "---", "[ ]", "---", " | "])
        .sym(),
    def("fuse", "Sicherung", "Fuse", Passive)
        .e(&["-[~~]-"])
        .s(&[" | ", "[|]", "[|]", " | "])
        .sym(),
    def("var_resistor", "Einstellbarer Widerstand", "Variable resistor", Passive)
        .e(&["     ^ ", "  __/  ", "-|_/_|-", "  /    "])
        .s(&["  |   ", " .-. ^", " | |/ ", " |/|  ", " '-'  ", "  |   "]),
    def("ntc", "Heißleiter (NTC)", "Thermistor (NTC)", Passive)
        .e(&["  ___  ", "-|___|-", "  NTC  "])
        .s(&[" |     ", ".-.    ", "| | NTC", "| |    ", "'-'    ", " |     "])
        .sym(),
    def("ptc", "Kaltleiter (PTC)", "Thermistor (PTC)", Passive)
        .e(&["  ___  ", "-|___|-", "  PTC  "])
        .s(&[" |     ", ".-.    ", "| | PTC", "| |    ", "'-'    ", " |     "])
        .sym(),
    def("ldr", "Fotowiderstand (LDR)", "Photoresistor (LDR)", Passive)
        .e(&["  \\\\ \\\\ ", "  ___  ", "-|___|-"])
        .s(&["    | ", "\\\\ .-.", " \\\\| |", "   | |", "   '-'", "    | "]),
    def("varistor", "Varistor (VDR)", "Varistor (VDR)", Passive)
        .e(&["  ___  ", "-|_U_|-"])
        .s(&[" | ", ".-.", "|U|", "'-'", " | "])
        .sym(),
    def("var_capacitor", "Drehkondensator", "Variable capacitor", Passive)
        .e(&["   ^", "-|/|-", " /  "])
        .s(&["  | ^", " ---/", " -/- ", " / | "]),
    // ---------------------------------------------------------- semiconductors
    def("diode", "Diode", "Diode", Semiconductor)
        .e(&["->|-"])
        .s(&[" | ", " v ", "---", " | "]),
    def("led", "Leuchtdiode (LED)", "LED", Semiconductor)
        .e(&["  //", "->|-"])
        .s(&[" |  ", " v //", "---  ", " |  "]),
    def("zener", "Z-Diode", "Zener diode", Semiconductor)
        .e(&["   _", "->|-", " -  "])
        .s(&["  |  ", "  v  ", ".---'", "  |  "]),
    def("photodiode", "Fotodiode", "Photodiode", Semiconductor)
        .e(&["\\\\  ", "->|-"])
        .s(&["  |  ", "\\\\v  ", "  ---", "  |  "]),
    def("npn", "Transistor NPN", "NPN transistor", Semiconductor)
        .e(&["   |", " |/ ", "-|  ", " |\\ ", "   v"]),
    def("pnp", "Transistor PNP", "PNP transistor", Semiconductor)
        .e(&["   |", " |< ", "-|  ", " |\\ ", "   |"]),
    def("thyristor", "Thyristor", "Thyristor", Semiconductor)
        .e(&["->|-", "  /  ", " |   "])
        .s(&["  | ", "  v ", "/---", "  | "]),
    def("schottky", "Schottky-Diode", "Schottky diode", Semiconductor)
        .e(&["  _ ", "->|-", " -  "])
        .s(&["  |  ", "  v  ", "S---'", "  |  "]),
    def("varicap", "Kapazitätsdiode", "Varactor diode", Semiconductor)
        .e(&["->||-"])
        .s(&[" | ", " v ", "---", "---", " | "]),
    def("phototransistor", "Fototransistor", "Phototransistor", Semiconductor)
        .e(&["\\\\    |", " \\\\ |/ ", "    |  ", "    |\\ ", "      v"])
        .fixed(),
    def("nmos", "MOSFET N-Kanal", "N-channel MOSFET", Semiconductor)
        .e(&["    |", " ||-'", "-||  ", " ||<.", "    |"])
        .s(&["   |   ", " ----- ", " ----- ", " ^   | ", "-'   '-"]),
    def("pmos", "MOSFET P-Kanal", "P-channel MOSFET", Semiconductor)
        .e(&["    |", " ||-'", "-||  ", " ||>.", "    |"])
        .s(&["   |   ", " ----- ", " ----- ", " v   | ", "-'   '-"]),
    def("njfet", "JFET N-Kanal", "N-channel JFET", Semiconductor)
        .e(&["    |", "  |-'", "->|  ", "  |-.", "    |"])
        .s(&["   |   ", "   v   ", " ----- ", " |   | ", "-'   '-"]),
    def("pjfet", "JFET P-Kanal", "P-channel JFET", Semiconductor)
        .e(&["    |", "  |-'", "-<|  ", "  |-.", "    |"])
        .s(&["   |   ", "   ^   ", " ----- ", " |   | ", "-'   '-"]),
    def("bridge", "Brückengleichrichter", "Bridge rectifier", Semiconductor)
        .e(&["  .-----.  ", "--| ~   |--", "  |  /  |  ", "--|   = |--", "  '-----'  "])
        .fixed(),
    def("optocoupler", "Optokoppler", "Optocoupler", Semiconductor)
        .e(&[
            "  .------------.  ",
            "--|--.      .--|--",
            "  |  v  ->|/   |  ",
            "  | ---   |\\   |  ",
            "--|--'      v--|--",
            "  '------------'  ",
        ])
        .fixed(),
    // ----------------------------------------------------------------- sources
    def("ground", "Masse", "Ground", Source)
        .s(&["  |  ", "-----", " --- ", "  -  "])
        .start(1),
    def("chassis", "Gehäusemasse", "Chassis ground", Source)
        .s(&["  |  ", "-----", "/ / /"])
        .start(1),
    def("vcc", "Versorgung (Pfeil)", "Supply (arrow)", Source)
        .s(&[" ^ ", " | "])
        .start(3),
    def("vbar", "Versorgung (Balken)", "Supply (bar)", Source)
        .s(&["---", " | "])
        .start(3),
    def("battery", "Batterie", "Battery", Source)
        .e(&["  +|    ", "---||---", "   |    "])
        .w(&["    |+  ", "---||---", "    |   "])
        .s(&["  |   ", "----- +", " ---  ", "  |   "])
        .start(1),
    def("battery_multi", "Batterie (mehrzellig)", "Battery (multi-cell)", Source)
        .e(&["  +|  |    ", "---||-||---", "   |  |    "])
        .w(&["    |  |+  ", "---||-||---", "    |  |   "])
        .s(&["  |   ", "----- +", " ---  ", "-----", " ---  ", "  |   "])
        .start(1),
    def("dc_source", "Gleichspannungsquelle", "DC voltage source", Source)
        .e(&["-(=)-"])
        .s(&[" | ", "(+)", "(-)", " | "]),
    def("ac_source", "Wechselspannungsquelle", "AC source", Source)
        .e(&["-(~)-"])
        .s(&[" | ", "(~)", " | "])
        .sym(),
    def("current_source", "Stromquelle", "Current source", Source)
        .e(&["-(->)-"])
        .s(&["  |  ", " (|) ", " (v) ", "  |  "]),
    def("signal_ground", "Signalmasse", "Signal ground", Source)
        .s(&["  |  ", "-----", " \\ / ", "  v  "])
        .start(1),
    def("generator", "Generator", "Generator", Source)
        .e(&["-(G)-"])
        .s(&[" | ", "(G)", " | "])
        .sym(),
    def("solar", "Solarzelle", "Solar cell", Source)
        .e(&["  \\\\ \\\\ ", "  +|    ", "---||---", "   |    "])
        .w(&[" \\\\ \\\\  ", "    |+  ", "---||---", "    |   "])
        .s(&["\\\\   |   ", " \\\\----- +", "    ---  ", "     |   "])
        .start(1),
    // ---------------------------------------------------------------- switches
    def("switch", "Schalter", "Switch", Switch)
        .e(&["   /  ", "-o/ o-"])
        .s(&[" | ", " o ", "  \\", " o ", " | "]),
    def("pushbutton", "Taster", "Push button", Switch)
        .e(&["  _|_  ", "-o   o-"])
        .w(&["-o___o-", "   |   "])
        .s(&[" | ", " o ", " |-", " o ", " | "])
        .n(&["  | ", "  o ", " -| ", "  o ", "  | "]),
    def("changeover", "Umschalter", "Changeover switch", Switch)
        .e(&["   o-", "-o/  ", "   o-"]),
    def("relay", "Relais", "Relay", Switch)
        .e(&[" .---. ", "-|   |-", " '---' ", "   :   ", " o/ o  "])
        .fixed(),
    def("nc_switch", "Öffner", "Normally closed switch", Switch)
        .e(&["  ___  ", "-o  |o-"])
        .s(&[" | ", " o ", " |-", " |o", " | "]),
    def("reed", "Reedschalter", "Reed switch", Switch)
        .e(&["  .---.  ", "-(o/ o)-", "  '---'  "])
        .fixed(),
    def("dip_switch", "DIP-Schalter (2-fach)", "DIP switch (2-way)", Switch)
        .e(&["  .---.  ", "--|o/o|--", "--|o/o|--", "  '---'  "])
        .fixed(),
    // ------------------------------------------------------------------- logic
    def("opamp", "Operationsverstärker", "Op-amp", Logic)
        .e(&["  |\\   ", "--|-\\  ", "  |  >--", "--|+/  ", "  |/   "])
        .s(&["  |   |  ", ".-+---+-.", " \\-   +/ ", "  \\   /  ", "   \\ /   ", "    v    ", "    |    "]),
    // The logic gates (European form) are made by `european_gates` and inserted here.
    def("dff", "D-Flipflop", "D flip-flop", Logic)
        .e(&["  .------.  ", "--|D    Q|--", "--|>C  /Q|--", "  '------'  "])
        .fixed(),
    def("rsff", "RS-Flipflop", "SR flip-flop", Logic)
        .e(&["  .------.  ", "--|S    Q|--", "--|R   /Q|--", "  '------'  "])
        .fixed(),
    def("jkff", "JK-Flipflop", "JK flip-flop", Logic)
        .e(&["  .------.  ", "--|J    Q|--", "--|>C    |  ", "--|K   /Q|--", "  '------'  "])
        .fixed(),
    def("regulator", "Spannungsregler", "Voltage regulator", Logic)
        .e(&["  .-------.  ", "--|IN  OUT|--", "  |  GND  |  ", "  '---+---'  ", "      |      "])
        .fixed(),
    def("ic8", "IC (8 Pins)", "IC (8 pins)", Logic)
        .e(&["  .--v--.  ", "--|1   8|--", "--|2   7|--", "--|3   6|--", "--|4   5|--", "  '-----'  "])
        .fixed(),
    def("ic14", "IC (14 Pins)", "IC (14 pins)", Logic)
        .e(&[
            "  .---v---.  ",
            "--|1    14|--",
            "--|2    13|--",
            "--|3    12|--",
            "--|4    11|--",
            "--|5    10|--",
            "--|6     9|--",
            "--|7     8|--",
            "  '-------'  ",
        ])
        .fixed(),
    // ------------------------------------------------------------------- other
    def("junction", "Verbindungspunkt", "Junction", Other).e(&["o"]).fixed(),
    def("node", "Knoten +", "Node +", Other).e(&["+"]).fixed(),
    def("terminal", "Anschluss", "Terminal", Other)
        .e(&["o--"])
        .s(&["o", "|", "|"]),
    def("lamp", "Lampe", "Lamp", Other)
        .e(&["-(X)-"])
        .s(&[" | ", "(X)", " | "])
        .sym(),
    def("motor", "Motor", "Motor", Other)
        .e(&["-(M)-"])
        .s(&[" | ", "(M)", " | "])
        .sym(),
    def("voltmeter", "Spannungsmesser", "Voltmeter", Other)
        .e(&["-(V)-"])
        .s(&[" | ", "(V)", " | "])
        .sym(),
    def("ammeter", "Strommesser", "Ammeter", Other)
        .e(&["-(A)-"])
        .s(&[" | ", "(A)", " | "])
        .sym(),
    def("speaker", "Lautsprecher", "Speaker", Other)
        .e(&["  .-./|", "--| | |", "--| | |", "  '-'\\|"])
        .s(&[" | | ", ".---.", "|   |", "'---'", "/   \\", "-----"]),
    def("antenna", "Antenne", "Antenna", Other)
        .s(&[" | ", " | ", "/|\\"])
        .n(&["\\|/", " | ", " | "])
        .start(3),
    def("arrow", "Pfeil", "Arrow", Other).e(&["-->"]).s(&["|", "|", "v"]),
    def("socket", "Buchse", "Socket", Other).e(&["--("]).s(&["|", "|", "^"]),
    def("cross_hop", "Kreuzung ohne Verbindung", "Crossing, not connected", Other)
        .e(&[" | ", "-)-", " | "])
        .fixed(),
    def("cross_dot", "Kreuzung mit Verbindung", "Crossing, connected", Other)
        .e(&[" | ", "-o-", " | "])
        .fixed(),
    def("buzzer", "Summer", "Buzzer", Other)
        .e(&["  ___  ", "-|   |-", "  \\_/  "])
        .s(&[" |   ", ".-.  ", "| |) ", "'-'  ", " |   "]),
];

pub fn builtin() -> Vec<Symbol> {
    let mut out = Vec::new();
    for d in DEFS {
        // The logic gates (European form) come right before the flip-flops.
        if d.id == "dff" {
            out.extend(european_gates());
        }
        out.push(d.build());
    }
    out
}

/// Logic gates in the European form (IEC 60617 / DIN EN 60617): a rectangle with the
/// function written inside (&, >=1, =1, 1) and a small circle `o` at a negated output.
fn european_gates() -> Vec<Symbol> {
    // id, German, English, label, negated, inputs
    let list: [(&str, &str, &str, &str, bool, usize); 10] = [
        ("and", "UND (&)", "AND (&)", "&", false, 2),
        ("nand", "NAND (&, negiert)", "NAND (&, negated)", "&", true, 2),
        ("or", "ODER (>=1)", "OR (>=1)", ">=1", false, 2),
        ("nor", "NOR (>=1, negiert)", "NOR (>=1, negated)", ">=1", true, 2),
        ("xor", "Exklusiv-ODER (=1)", "XOR (=1)", "=1", false, 2),
        ("xnor", "XNOR (=1, negiert)", "XNOR (=1, negated)", "=1", true, 2),
        ("not", "NICHT (1, Inverter)", "NOT (1, inverter)", "1", true, 1),
        ("buffer", "Treiber (1)", "Buffer (1)", "1", false, 1),
        ("and3", "UND, 3 Eingänge", "AND, 3 inputs", "&", false, 3),
        ("or3", "ODER, 3 Eingänge", "OR, 3 inputs", ">=1", false, 3),
    ];
    list.iter()
        .map(|&(id, de, en, label, negated, inputs)| Symbol {
            id: id.to_string(),
            name_de: de.to_string(),
            name_en: en.to_string(),
            category: Category::Logic,
            variants: gate_variants(label, negated, inputs),
            default_dir: 0,
        })
        .collect()
}

/// Draws one gate in all four directions. The label is never turned, so it stays readable.
fn gate_variants(label: &str, negated: bool, inputs: usize) -> [Art; 4] {
    let iw: usize = if inputs == 1 { 3 } else { 5 };
    let rows = if inputs == 1 { 1 } else { 3 };
    let out_row = rows / 2;
    let input_rows: Vec<usize> = match inputs {
        1 => vec![0],
        2 => vec![0, 2],
        _ => vec![0, 1, 2],
    };
    let pad = iw.saturating_sub(label.chars().count());
    let centred = format!("{}{}{}", " ".repeat(pad - pad / 2), label, " ".repeat(pad / 2));
    let lead_e = if negated { "o-" } else { "--" };
    let lead_w = if negated { "-o" } else { "--" };
    let edge = "-".repeat(iw);

    // Inputs on the left and output on the right (E), and mirrored (W).
    let mut e = vec![format!("  .{edge}.  ")];
    let mut w = vec![format!("  .{edge}.  ")];
    for r in 0..rows {
        let inside = if r == out_row { centred.clone() } else { " ".repeat(iw) };
        let is_in = input_rows.contains(&r);
        let is_out = r == out_row;
        e.push(format!("{}|{inside}|{}", if is_in { "--" } else { "  " }, if is_out { lead_e } else { "  " }));
        w.push(format!("{}|{inside}|{}", if is_out { lead_w } else { "  " }, if is_in { "--" } else { "  " }));
    }
    e.push(format!("  '{edge}'  "));
    w.push(format!("  '{edge}'  "));

    // Inputs on top and output at the bottom (S), and the other way round (N).
    let width = iw + 2;
    let centre = width / 2;
    let in_cols: Vec<usize> = match inputs {
        1 => vec![centre],
        2 => vec![centre - 1, centre + 1],
        _ => vec![centre - 2, centre, centre + 2],
    };
    let pins = |cols: &[usize]| -> String { (0..width).map(|c| if cols.contains(&c) { '|' } else { ' ' }).collect() };
    let one = |ch: char| -> String { (0..width).map(|c| if c == centre { ch } else { ' ' }).collect() };
    let top = format!(".{edge}.");
    let mid = format!("|{centred}|");
    let bottom = format!("'{edge}'");
    let mut s = vec![pins(&in_cols), top.clone(), mid.clone(), bottom.clone()];
    if negated {
        s.push(one('o'));
    }
    s.push(one('|'));
    let mut n = vec![one('|')];
    if negated {
        n.push(one('o'));
    }
    n.extend([top, mid, bottom, pins(&in_cols)]);

    [Art::from_lines(&e), Art::from_lines(&s), Art::from_lines(&w), Art::from_lines(&n)]
}

/// A component the person made or imported. Stored with the app settings and in library files.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserSymbol {
    pub name: String,
    /// Directions E, S, W, N; missing ones are derived by turning.
    #[serde(default)]
    pub e: Vec<String>,
    #[serde(default)]
    pub s: Vec<String>,
    #[serde(default)]
    pub w: Vec<String>,
    #[serde(default)]
    pub n: Vec<String>,
}

impl UserSymbol {
    pub fn from_art(name: &str, art: &Art) -> Self {
        Self { name: name.to_string(), e: art.lines(), s: vec![], w: vec![], n: vec![] }
    }

    pub fn to_symbol(&self, index: usize) -> Symbol {
        let pick = |v: &Vec<String>| if v.is_empty() { None } else { Some(Art::from_lines(v)) };
        let e = pick(&self.e);
        let s = pick(&self.s);
        let (e, s) = match (e, s) {
            (Some(e), Some(s)) => (e, s),
            (Some(e), None) => {
                let s = e.rotate_cw();
                (e, s)
            }
            (None, Some(s)) => (s.rotate_ccw(), s),
            (None, None) => (Art::from_lines(&["?"]), Art::from_lines(&["?"])),
        };
        let w = pick(&self.w).unwrap_or_else(|| e.rotate_180());
        let n = pick(&self.n).unwrap_or_else(|| s.rotate_180());
        Symbol {
            id: format!("user-{index}"),
            name_de: self.name.clone(),
            name_en: self.name.clone(),
            category: Category::User,
            variants: [e, s, w, n],
            default_dir: 0,
        }
    }
}

/// A library file: `{ "format": "ascii-circuit-library", "components": [ ... ] }`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LibraryFile {
    #[serde(default = "library_format")]
    pub format: String,
    pub components: Vec<UserSymbol>,
}

fn library_format() -> String {
    "ascii-circuit-library".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_symbols_build() {
        let all = builtin();
        assert!(all.len() > 40);
        for s in &all {
            for v in &s.variants {
                assert!(!v.is_blank(), "{} has an empty direction", s.id);
            }
        }
    }
}

#[cfg(test)]
mod dump {
    #[test]
    #[ignore]
    fn print_all() {
        for s in super::builtin() {
            println!("== {} ==", s.name_en);
            let h = s.variants.iter().map(|v| v.h).max().unwrap();
            for y in 0..h {
                let mut line = String::new();
                for v in &s.variants {
                    let row = if y < v.h { v.lines()[y].clone() } else { " ".repeat(v.w) };
                    line.push_str(&format!("{:<14}", row));
                }
                println!("{}", line.trim_end());
            }
        }
    }
}
