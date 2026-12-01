//! The character grid (the drawing) and small blocks of characters ("art")
//! that can be stamped onto it, rotated and mirrored.

use serde::{Deserialize, Serialize};

/// A rectangle of cells, inclusive on both ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CellRect {
    pub x0: i32,
    pub y0: i32,
    pub x1: i32,
    pub y1: i32,
}

impl CellRect {
    pub fn from_points(a: (i32, i32), b: (i32, i32)) -> Self {
        Self { x0: a.0.min(b.0), y0: a.1.min(b.1), x1: a.0.max(b.0), y1: a.1.max(b.1) }
    }
    pub fn width(&self) -> i32 {
        self.x1 - self.x0 + 1
    }
    pub fn height(&self) -> i32 {
        self.y1 - self.y0 + 1
    }
    pub fn contains(&self, p: (i32, i32)) -> bool {
        p.0 >= self.x0 && p.0 <= self.x1 && p.1 >= self.y0 && p.1 <= self.y1
    }
    pub fn translate(&self, dx: i32, dy: i32) -> Self {
        Self { x0: self.x0 + dx, y0: self.y0 + dy, x1: self.x1 + dx, y1: self.y1 + dy }
    }
}

/// A free-standing block of characters (a component symbol, a clipboard, a selection).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Art {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<char>,
}

impl Art {
    pub fn empty(w: usize, h: usize) -> Self {
        Self { w, h, cells: vec![' '; w * h] }
    }

    pub fn from_lines<S: AsRef<str>>(lines: &[S]) -> Self {
        let h = lines.len().max(1);
        let w = lines.iter().map(|l| l.as_ref().chars().count()).max().unwrap_or(1).max(1);
        let mut art = Self::empty(w, h);
        for (y, l) in lines.iter().enumerate() {
            for (x, c) in l.as_ref().chars().enumerate() {
                art.cells[y * w + x] = sanitize(c);
            }
        }
        art
    }

    /// Builds art from plain text. Tabs become spaces, trailing empty lines are dropped.
    pub fn from_text(text: &str) -> Self {
        // Non-breaking spaces (from our own protected copies) count as ordinary spaces.
        let text = text.replace("\r\n", "\n").replace('\r', "\n").replace('\t', "    ").replace('\u{a0}', " ");
        let mut lines: Vec<&str> = text.split('\n').collect();
        while lines.len() > 1 && lines.last().map(|l| l.trim().is_empty()).unwrap_or(false) {
            lines.pop();
        }
        Self::from_lines(&lines)
    }

    pub fn get(&self, x: usize, y: usize) -> char {
        self.cells[y * self.w + x]
    }

    pub fn set(&mut self, x: usize, y: usize, c: char) {
        self.cells[y * self.w + x] = c;
    }

    pub fn lines(&self) -> Vec<String> {
        (0..self.h)
            .map(|y| (0..self.w).map(|x| self.get(x, y)).collect::<String>())
            .collect()
    }

    pub fn to_text(&self) -> String {
        let mut out: Vec<String> = self.lines().into_iter().map(|l| l.trim_end().to_string()).collect();
        while out.len() > 1 && out.last().map(|l| l.is_empty()).unwrap_or(false) {
            out.pop();
        }
        out.join("\n")
    }

    /// Turned by 180 degrees (direction characters swapped accordingly).
    pub fn rotate_180(&self) -> Self {
        let mut out = Self::empty(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                out.set(self.w - 1 - x, self.h - 1 - y, map_rot180(self.get(x, y)));
            }
        }
        out
    }

    /// Turned by 90 degrees clockwise.
    pub fn rotate_cw(&self) -> Self {
        let mut out = Self::empty(self.h, self.w);
        for y in 0..self.h {
            for x in 0..self.w {
                // (x, y) -> (h-1-y, x)
                out.set(self.h - 1 - y, x, map_rot_cw(self.get(x, y)));
            }
        }
        out
    }

    /// Turned by 90 degrees counter-clockwise.
    pub fn rotate_ccw(&self) -> Self {
        self.rotate_cw().rotate_180()
    }

    /// Mirrored left to right.
    pub fn mirror_h(&self) -> Self {
        let mut out = Self::empty(self.w, self.h);
        for y in 0..self.h {
            for x in 0..self.w {
                out.set(self.w - 1 - x, y, map_mirror_h(self.get(x, y)));
            }
        }
        out
    }

    /// For each row, the range between the first and last visible character.
    /// Spaces inside that range cover what lies beneath; spaces outside are see-through.
    pub fn row_spans(&self) -> Vec<Option<(usize, usize)>> {
        (0..self.h)
            .map(|y| {
                let first = (0..self.w).find(|&x| self.get(x, y) != ' ');
                let last = (0..self.w).rev().find(|&x| self.get(x, y) != ' ');
                match (first, last) {
                    (Some(a), Some(b)) => Some((a, b)),
                    _ => None,
                }
            })
            .collect()
    }

    pub fn is_blank(&self) -> bool {
        self.cells.iter().all(|c| *c == ' ')
    }
}

fn sanitize(c: char) -> char {
    if c.is_control() {
        ' '
    } else {
        c
    }
}

fn map_rot180(c: char) -> char {
    match c {
        '<' => '>',
        '>' => '<',
        '^' => 'v',
        'v' => '^',
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        '.' => '\'',
        '\'' => '.',
        ',' => '`',
        '`' => ',',
        _ => c,
    }
}

fn map_rot_cw(c: char) -> char {
    match c {
        '-' => '|',
        '|' => '-',
        '_' => '|',
        '/' => '\\',
        '\\' => '/',
        '>' => 'v',
        'v' => '<',
        '<' => '^',
        '^' => '>',
        '(' => '^',
        ')' => 'v',
        '=' => '"',
        '"' => '=',
        _ => c,
    }
}

fn map_mirror_h(c: char) -> char {
    match c {
        '/' => '\\',
        '\\' => '/',
        '<' => '>',
        '>' => '<',
        '(' => ')',
        ')' => '(',
        '[' => ']',
        ']' => '[',
        '{' => '}',
        '}' => '{',
        _ => c,
    }
}

/// The drawing: a fixed-size grid of characters.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Grid {
    pub w: usize,
    pub h: usize,
    cells: Vec<char>,
}

impl Grid {
    pub fn new(w: usize, h: usize) -> Self {
        Self { w, h, cells: vec![' '; w * h] }
    }

    pub fn in_bounds(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.w && (y as usize) < self.h
    }

    pub fn get(&self, x: i32, y: i32) -> char {
        if self.in_bounds(x, y) {
            self.cells[y as usize * self.w + x as usize]
        } else {
            ' '
        }
    }

    pub fn set(&mut self, x: i32, y: i32, c: char) {
        if self.in_bounds(x, y) {
            self.cells[y as usize * self.w + x as usize] = sanitize(c);
        }
    }

    pub fn clear(&mut self) {
        self.cells.iter_mut().for_each(|c| *c = ' ');
    }

    pub fn is_empty(&self) -> bool {
        self.cells.iter().all(|c| *c == ' ')
    }

    pub fn resize(&mut self, w: usize, h: usize) {
        let w = w.clamp(8, 1000);
        let h = h.clamp(4, 1000);
        let mut next = Grid::new(w, h);
        for y in 0..self.h.min(h) {
            for x in 0..self.w.min(w) {
                next.cells[y * w + x] = self.cells[y * self.w + x];
            }
        }
        *self = next;
    }

    /// Stamps art with its top-left corner at (x, y). Spaces inside a row's span cover what lies beneath.
    pub fn stamp(&mut self, art: &Art, x: i32, y: i32) {
        let spans = art.row_spans();
        for ay in 0..art.h {
            let Some((a, b)) = spans[ay] else { continue };
            for ax in a..=b {
                self.set(x + ax as i32, y + ay as i32, art.get(ax, ay));
            }
        }
    }

    /// Copies a rectangle out of the grid.
    pub fn extract(&self, r: CellRect) -> Art {
        let mut art = Art::empty(r.width().max(1) as usize, r.height().max(1) as usize);
        for y in 0..art.h {
            for x in 0..art.w {
                art.set(x, y, self.get(r.x0 + x as i32, r.y0 + y as i32));
            }
        }
        art
    }

    pub fn clear_rect(&mut self, r: CellRect) {
        for y in r.y0..=r.y1 {
            for x in r.x0..=r.x1 {
                self.set(x, y, ' ');
            }
        }
    }

    pub fn full_rect(&self) -> CellRect {
        CellRect { x0: 0, y0: 0, x1: self.w as i32 - 1, y1: self.h as i32 - 1 }
    }

    /// The smallest rectangle holding every visible character.
    pub fn used_rect(&self) -> Option<CellRect> {
        let mut r: Option<CellRect> = None;
        for y in 0..self.h as i32 {
            for x in 0..self.w as i32 {
                if self.get(x, y) != ' ' {
                    r = Some(match r {
                        None => CellRect { x0: x, y0: y, x1: x, y1: y },
                        Some(r) => CellRect { x0: r.x0.min(x), y0: r.y0.min(y), x1: r.x1.max(x), y1: r.y1.max(y) },
                    });
                }
            }
        }
        r
    }

    /// The drawing as plain text, trimmed of empty margins on the right and bottom
    /// (the left margin is removed too, so the circuit starts at column 0).
    pub fn to_ascii(&self) -> String {
        match self.used_rect() {
            Some(r) => self.extract(CellRect { x0: r.x0, y0: r.y0, x1: r.x1, y1: r.y1 }).to_text(),
            None => String::new(),
        }
    }

    pub fn insert_row(&mut self, y: i32) {
        if y < 0 || y as usize >= self.h {
            return;
        }
        let y = y as usize;
        for row in (y + 1..self.h).rev() {
            for x in 0..self.w {
                self.cells[row * self.w + x] = self.cells[(row - 1) * self.w + x];
            }
        }
        for x in 0..self.w {
            self.cells[y * self.w + x] = ' ';
        }
    }

    pub fn delete_row(&mut self, y: i32) {
        if y < 0 || y as usize >= self.h {
            return;
        }
        let y = y as usize;
        for row in y..self.h - 1 {
            for x in 0..self.w {
                self.cells[row * self.w + x] = self.cells[(row + 1) * self.w + x];
            }
        }
        let last = self.h - 1;
        for x in 0..self.w {
            self.cells[last * self.w + x] = ' ';
        }
    }

    pub fn insert_col(&mut self, x: i32) {
        if x < 0 || x as usize >= self.w {
            return;
        }
        let x = x as usize;
        for row in 0..self.h {
            for col in (x + 1..self.w).rev() {
                self.cells[row * self.w + col] = self.cells[row * self.w + col - 1];
            }
            self.cells[row * self.w + x] = ' ';
        }
    }

    pub fn delete_col(&mut self, x: i32) {
        if x < 0 || x as usize >= self.w {
            return;
        }
        let x = x as usize;
        for row in 0..self.h {
            for col in x..self.w - 1 {
                self.cells[row * self.w + col] = self.cells[row * self.w + col + 1];
            }
            self.cells[row * self.w + self.w - 1] = ' ';
        }
    }

    /// Lines of the full grid (no trimming), used for saving.
    pub fn rows(&self) -> Vec<String> {
        (0..self.h)
            .map(|y| self.cells[y * self.w..(y + 1) * self.w].iter().collect::<String>().trim_end().to_string())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotate_roundtrip() {
        let a = Art::from_lines(&["->|-", " ab "]);
        assert_eq!(a.rotate_180().rotate_180(), a);
        assert_eq!(a.rotate_cw().rotate_cw().rotate_cw().rotate_cw().lines(), a.lines().iter().map(|l| l.replace('_', "_")).collect::<Vec<_>>());
    }

    #[test]
    fn stamp_keeps_outside_spaces_transparent() {
        let mut g = Grid::new(10, 3);
        for x in 0..10 {
            g.set(x, 1, '-');
        }
        g.stamp(&Art::from_lines(&["  x  ", "     "]), 2, 0);
        assert_eq!(g.get(2, 1), '-');
        assert_eq!(g.get(4, 0), 'x');
    }

    #[test]
    fn ascii_trims() {
        let mut g = Grid::new(10, 5);
        g.set(3, 2, 'a');
        g.set(5, 3, 'b');
        assert_eq!(g.to_ascii(), "a\n  b");
    }

    #[test]
    fn insert_delete_rows_cols() {
        let mut g = Grid::new(4, 4);
        g.set(1, 1, 'x');
        g.insert_row(0);
        assert_eq!(g.get(1, 2), 'x');
        g.delete_row(0);
        assert_eq!(g.get(1, 1), 'x');
        g.insert_col(0);
        assert_eq!(g.get(2, 1), 'x');
        g.delete_col(0);
        assert_eq!(g.get(1, 1), 'x');
    }
}
