//! Output formats: plain ASCII, Unicode box-drawing lines and an SVG image.

/// Turns ASCII wires (`- | + . '`) into Unicode box-drawing lines (`─ │ ┌ ┐ └ ┘ ├ ┤ ┬ ┴ ┼`).
/// Corners and crossings are chosen from what they connect to; dots and quotes that
/// don't touch a line (in text, for example) stay as they are.
pub fn to_unicode(text: &str) -> String {
    let rows: Vec<Vec<char>> = text.lines().map(|l| l.chars().collect()).collect();
    let at = |x: isize, y: isize| -> char {
        if x < 0 || y < 0 {
            return ' ';
        }
        rows.get(y as usize).and_then(|r| r.get(x as usize)).copied().unwrap_or(' ')
    };
    // What a neighbour must be so that a corner connects to it.
    let joins_h = |c: char| matches!(c, '-' | '+' | 'o');
    let joins_up = |c: char| matches!(c, '|' | '+' | '.' | 'o');
    let joins_down = |c: char| matches!(c, '|' | '+' | '\'' | 'o');

    let mut out = String::with_capacity(text.len() * 2);
    for (y, row) in rows.iter().enumerate() {
        for (x, &c) in row.iter().enumerate() {
            let (xi, yi) = (x as isize, y as isize);
            let mapped = match c {
                '-' if joins_h(at(xi - 1, yi)) || joins_h(at(xi + 1, yi)) || is_corner(at(xi - 1, yi)) || is_corner(at(xi + 1, yi)) => '─',
                '|' => '│',
                '+' | '.' | '\'' => {
                    let l = joins_h(at(xi - 1, yi)) || at(xi - 1, yi) == '-';
                    let r = joins_h(at(xi + 1, yi)) || at(xi + 1, yi) == '-';
                    let u = c != '.' && joins_up(at(xi, yi - 1));
                    let d = c != '\'' && joins_down(at(xi, yi + 1));
                    match (u, d, l, r) {
                        (false, true, false, true) => '┌',
                        (false, true, true, false) => '┐',
                        (true, false, false, true) => '└',
                        (true, false, true, false) => '┘',
                        (true, true, false, true) => '├',
                        (true, true, true, false) => '┤',
                        (false, true, true, true) => '┬',
                        (true, false, true, true) => '┴',
                        (true, true, true, true) => '┼',
                        (false, false, true, true) | (false, false, true, false) | (false, false, false, true) if c == '+' => '─',
                        (true, true, false, false) => '│',
                        _ => c,
                    }
                }
                _ => c,
            };
            out.push(mapped);
        }
        if y + 1 < rows.len() {
            out.push('\n');
        }
    }
    out
}

fn is_corner(c: char) -> bool {
    matches!(c, '.' | '\'')
}

/// An SVG picture of the drawing: monospaced text on a rounded card.
pub fn to_svg(text: &str, dark: bool) -> String {
    let lines: Vec<&str> = text.lines().collect();
    let cols = lines.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(1);
    let font = 14.0_f32;
    let cw = font * 0.6;
    let lh = font * 1.25;
    let pad = 24.0;
    let w = cols as f32 * cw + pad * 2.0;
    let h = lines.len().max(1) as f32 * lh + pad * 2.0;
    let (bg, ink) = if dark { ("#0a0d14", "#e6ebf5") } else { ("#ffffff", "#121722") };
    let mut svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w:.0}\" height=\"{h:.0}\" viewBox=\"0 0 {w:.1} {h:.1}\">\n\
         <rect width=\"100%\" height=\"100%\" rx=\"14\" fill=\"{bg}\"/>\n\
         <g font-family=\"'JetBrains Mono', 'SF Mono', Menlo, Consolas, 'DejaVu Sans Mono', monospace\" font-size=\"{font}\" fill=\"{ink}\" xml:space=\"preserve\">\n"
    );
    for (i, line) in lines.iter().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let y = pad + (i as f32 + 0.8) * lh;
        // textLength keeps every character on its grid cell even if the viewer's font differs.
        let len = line.chars().count() as f32 * cw;
        svg.push_str(&format!(
            "<text x=\"{pad:.1}\" y=\"{y:.1}\" textLength=\"{len:.1}\" lengthAdjust=\"spacingAndGlyphs\">{}</text>\n",
            escape(line)
        ));
    }
    svg.push_str("</g>\n</svg>\n");
    svg
}

fn escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resistor_and_wire_become_box_lines() {
        let ascii = " |\n.-.\n| |\n'-'\n |";
        assert_eq!(to_unicode(ascii), " │\n┌─┐\n│ │\n└─┘\n │");
        assert_eq!(to_unicode("---.\n   |"), "───┐\n   │");
        assert_eq!(to_unicode("--+--\n  |"), "──┬──\n  │");
    }

    #[test]
    fn text_stays_text() {
        assert_eq!(to_unicode("Fig. 1 - it's ok"), "Fig. 1 - it's ok");
    }

    #[test]
    fn svg_escapes() {
        let svg = to_svg("->|-\na<b", true);
        assert!(svg.contains("-&gt;|-"));
        assert!(svg.contains("a&lt;b"));
    }
}

#[cfg(test)]
mod copy_tests {
    #[test]
    fn html_block_keeps_columns_and_escapes() {
        let drawing = "  .-.\n  | |\n->|-<";
        let html = crate::io::html_block(drawing);
        assert!(html.starts_with("<pre"));
        assert!(html.contains("white-space:pre"));
        assert!(html.contains("  .-.\n  | |\n-&gt;|-&lt;"));
    }

    #[test]
    fn copied_lines_keep_their_offsets() {
        // Every line keeps its own leading spaces relative to the leftmost character.
        let mut g = crate::grid::Grid::new(20, 5);
        g.set(5, 0, '.');
        g.set(4, 1, '|');
        g.set(6, 1, '|');
        assert_eq!(g.to_ascii(), " .\n| |");
    }
}

/// Replaces the spaces at the start of every line by non-breaking spaces (U+00A0).
/// Programs like Teams remove ordinary leading spaces when pasting, which shifts lines;
/// non-breaking spaces are just as wide in a monospaced font and stay.
pub fn protect_indent(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let n = line.chars().take_while(|c| *c == ' ').count();
            format!("{}{}", "\u{a0}".repeat(n), &line[n..])
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod indent_tests {
    #[test]
    fn leading_spaces_become_non_breaking() {
        let out = super::protect_indent(" .-.\n| |\n   x  y");
        assert_eq!(out, "\u{a0}.-.\n| |\n\u{a0}\u{a0}\u{a0}x  y");
        // Pasting it back gives the same drawing.
        assert_eq!(crate::grid::Art::from_text(&out).to_text(), " .-.\n| |\n   x  y");
    }
}
