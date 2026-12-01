//! Drawing operations on the grid: wires, free lines, boxes.

use crate::grid::Grid;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CornerStyle {
    /// `+`
    Plus,
    /// `.` at the top and `'` at the bottom
    Round,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrossStyle {
    /// The new wire simply runs over the old one.
    Over,
    /// Where a horizontal wire crosses a vertical one, draw a hop `)`.
    Hop,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WireStyle {
    pub corner: CornerStyle,
    pub cross: CrossStyle,
    /// Put a junction dot `o` where a wire ends on the side of another wire.
    pub junction_dots: bool,
}

impl Default for WireStyle {
    fn default() -> Self {
        Self { corner: CornerStyle::Round, cross: CrossStyle::Over, junction_dots: true }
    }
}

fn is_h(c: char) -> bool {
    c == '-'
}
fn is_v(c: char) -> bool {
    c == '|'
}

fn hline(g: &mut Grid, x0: i32, x1: i32, y: i32, style: &WireStyle) {
    let (a, b) = (x0.min(x1), x0.max(x1));
    for x in a..=b {
        let old = g.get(x, y);
        let c = if is_v(old) && x != a && x != b {
            match style.cross {
                CrossStyle::Over => '|',
                CrossStyle::Hop => ')',
            }
        } else {
            '-'
        };
        g.set(x, y, c);
    }
}

fn vline(g: &mut Grid, x: i32, y0: i32, y1: i32) {
    let (a, b) = (y0.min(y1), y0.max(y1));
    for y in a..=b {
        let old = g.get(x, y);
        let c = if (is_h(old) || old == ')') && y != a && y != b { old } else { '|' };
        g.set(x, y, c);
    }
}

/// An orthogonal wire from `a` to `b` with one bend.
/// `horizontal_first`: leave `a` sideways, then go up or down.
pub fn wire(g: &mut Grid, a: (i32, i32), b: (i32, i32), horizontal_first: bool, style: &WireStyle) {
    let before = g.clone();
    let (ax, ay) = a;
    let (bx, by) = b;
    if ay == by {
        hline(g, ax, bx, ay, style);
    } else if ax == bx {
        vline(g, ax, ay, by);
    } else if horizontal_first {
        hline(g, ax, bx, ay, style);
        vline(g, bx, ay, by);
        g.set(bx, ay, corner_char(style, by > ay));
    } else {
        vline(g, ax, ay, by);
        hline(g, ax, bx, by, style);
        g.set(ax, by, corner_char(style, ay > by));
    }
    // Ends that land on the side of an existing wire become junctions.
    for (p, arriving_horizontal) in [(a, horizontal_first || ay == by), (b, if ay == by { true } else if ax == bx { false } else { !horizontal_first })] {
        let old = before.get(p.0, p.1);
        let landing_on_side = if arriving_horizontal { is_v(old) } else { is_h(old) };
        if landing_on_side && style.junction_dots {
            g.set(p.0, p.1, 'o');
        } else if landing_on_side {
            g.set(p.0, p.1, '+');
        } else if old == 'o' || old == '+' {
            g.set(p.0, p.1, old);
        }
    }
}

/// `going_down`: the vertical part leaves the corner downwards.
fn corner_char(style: &WireStyle, going_down: bool) -> char {
    match style.corner {
        CornerStyle::Plus => '+',
        CornerStyle::Round => {
            if going_down {
                '.'
            } else {
                '\''
            }
        }
    }
}

/// A straight line in any direction, drawn with `- | / \`.
pub fn line(g: &mut Grid, a: (i32, i32), b: (i32, i32)) {
    let (mut x, mut y) = a;
    let dx = (b.0 - a.0).abs();
    let dy = -(b.1 - a.1).abs();
    let sx = if a.0 < b.0 { 1 } else { -1 };
    let sy = if a.1 < b.1 { 1 } else { -1 };
    let ch = if dy == 0 {
        '-'
    } else if dx == 0 {
        '|'
    } else {
        let ratio = dx as f32 / (-dy) as f32;
        if ratio > 3.0 {
            '-'
        } else if ratio < 0.34 {
            '|'
        } else if sx == sy {
            '\\'
        } else {
            '/'
        }
    };
    let mut err = dx + dy;
    loop {
        g.set(x, y, ch);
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
}

/// A rectangle outline.
pub fn rect(g: &mut Grid, a: (i32, i32), b: (i32, i32), corner: CornerStyle) {
    let (x0, x1) = (a.0.min(b.0), a.0.max(b.0));
    let (y0, y1) = (a.1.min(b.1), a.1.max(b.1));
    for x in x0..=x1 {
        g.set(x, y0, '-');
        g.set(x, y1, '-');
    }
    for y in y0..=y1 {
        g.set(x0, y, '|');
        g.set(x1, y, '|');
    }
    let (top, bottom) = match corner {
        CornerStyle::Plus => ('+', '+'),
        CornerStyle::Round => ('.', '\''),
    };
    if x0 != x1 || y0 != y1 {
        g.set(x0, y0, top);
        g.set(x1, y0, top);
        g.set(x0, y1, bottom);
        g.set(x1, y1, bottom);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wire_with_round_corner() {
        let mut g = Grid::new(6, 4);
        wire(&mut g, (0, 0), (3, 2), true, &WireStyle::default());
        assert_eq!(g.to_ascii(), "---.\n   |\n   |");
    }

    #[test]
    fn wire_t_junction() {
        let mut g = Grid::new(6, 5);
        wire(&mut g, (2, 0), (2, 4), true, &WireStyle::default());
        wire(&mut g, (2, 2), (5, 2), true, &WireStyle::default());
        assert_eq!(g.get(2, 2), 'o');
    }

    #[test]
    fn diagonal_line() {
        let mut g = Grid::new(4, 4);
        line(&mut g, (0, 3), (3, 0));
        assert_eq!(g.get(0, 3), '/');
        assert_eq!(g.get(3, 0), '/');
    }
}
