//! Letterpress details and controls shared between the counter and the field.
use super::*;

pub(super) const NIGHT: u32 = 0x101b2b;
pub(super) const DECK: u32 = 0x163144;
pub(super) const TILE: u32 = 0x20455a;
pub(super) const RIM: u32 = 0x397080;
pub(super) const SEA: u32 = 0x186166;
pub(super) const LAGOON: u32 = 0x90f3d1;
pub(super) const CLOUD: u32 = 0xb8d9dc;
pub(super) const LETTER: u32 = 0xfff3d4;
pub(super) const HONEY: u32 = 0xffcb6d;
pub(super) const RED: u32 = 0xb83e42;
pub(super) const SALMON: u32 = 0xff9982;

/// A small chamfer keeps long lists of buttons from looking like a grid.
fn cut(a: &mut Art, [x, y, w, h]: Box4, c: u32) {
    a.rect([x + 4, y, w - 8, h], c);
    a.rect([x + 2, y + 2, w - 4, h - 4], c);
    a.rect([x, y + 4, w, h - 8], c);
}

pub(super) fn slab(a: &mut Art, b: Box4, fill: u32, edge: u32) {
    let [x, y, w, h] = b;
    cut(a, [x, y + 3, w, h], 0x091829);
    cut(a, b, edge);
    cut(a, [x + 1, y + 1, w - 2, h - 2], fill);
    a.rect([x + 6, y + 1, w - 12, 1], blend(fill, edge, 85));
}

pub(super) fn dash(a: &mut Art, x: i32, y: i32, w: i32, c: u32) {
    for dx in (0..w).step_by(9) {
        a.rect([x + dx, y, 5.min(w - dx), 1], c);
    }
}

pub(super) fn envelope(a: &mut Art, x: i32, y: i32) {
    a.rect([x - 1, y - 1, 34, 24], NIGHT);
    a.rect([x, y, 32, 22], LETTER);
    a.rect([x, y + 20, 32, 2], 0xe1b784);
    for i in 0..8 {
        for dx in [2 * i, 30 - 2 * i] {
            a.rect([x + dx, y + 2 + i, 2, 2], 0xbd8356);
            a.rect([x + dx, y + 18 - i, 2, 1], 0xe1b784);
        }
    }
    a.gem(x + 16, y + 10, 5, RED);
    a.gem(x + 16, y + 9, 2, SALMON);
}

/// Diagonal airmail stripes. Keep the teeth inside the paper margin.
pub(super) fn letter(a: &mut Art, b: Box4) {
    let [x, y, w, h] = b;
    slab(a, b, LETTER, 0xe5bc89);
    for dy in [y + 5, y + h - 11] {
        for dx in (8..w - 23).step_by(22) {
            let c = if (dx / 22) % 2 == 0 {
                0xe66958
            } else {
                0x418986
            };
            for j in 0..6 {
                a.rect([x + dx + 5 - j, dy + j, 13, 1], c);
            }
        }
    }
}

pub(super) fn stamp(a: &mut Art, x: i32, y: i32, icon: usize, bg: u32) {
    a.rect([x, y, 56, 56], 0xfffdf0);
    a.rect([x + 5, y + 5, 46, 46], SEA);
    for t in (0..56).step_by(8) {
        for d in [0, 56] {
            a.gem(x + d, y + t, 2, bg);
            a.gem(x + t, y + d, 2, bg);
        }
    }
    a.icon(icon, x + 6, y + 6, 44);
}

pub(super) fn cancel(a: &mut Art, x: i32, y: i32, label: &str, c: u32) {
    for r in [30, 26] {
        for t in -r..=r {
            let d = ((r * r - t * t) as f32).sqrt().round() as i32;
            for s in [-d, d] {
                a.rect([x + s, y + t, 2, 2], c);
                a.rect([x + t, y + s, 2, 2], c);
            }
        }
    }
    for d in [-10, 10] {
        a.rect([x - 24, y + d, 48, 1], c);
        a.gem(x, y + d * 2, 3, c);
    }
    a.center(x, y - 8, 14, c, label);
    for dx in 0i32..58 {
        for dy in [-8, 0, 8] {
            let wave = ((dx % 24 - 12).abs() - 6) / 2;
            a.rect([x - 89 + dx, y + dy + wave, 1, 2], c);
        }
    }
}

pub(super) fn caption(a: &mut Art, x: i32, y: i32, w: i32, s: &str) {
    a.rect([x, y + 2, 4, 16], LAGOON);
    a.bold(x + 12, y, 18, LETTER, s);
    let used = a.width(s, 18, 1) + 24;
    dash(a, x + used, y + 10, w - used, RIM);
}

pub(super) fn button(a: &mut Art, b: Box4, cmd: &str, text: &str, primary: bool) {
    let [x, y, w, h] = b;
    let hot = !cmd.is_empty() && inside(b, a.pointer);
    let (fill, edge, fg) = if cmd.is_empty() {
        (DECK, TILE, 0x79989f)
    } else if hot {
        (HONEY, LETTER, NIGHT)
    } else if primary {
        (LAGOON, LETTER, NIGHT)
    } else {
        (TILE, RIM, LETTER)
    };
    slab(a, b, fill, edge);
    let n = (h / 2 - 1).clamp(14, 18);
    let top = y + (h - n) / 2 - 1;
    if a.width(text, n, 1) <= w - 10 {
        a.center(x + w / 2, top, n, fg, text);
    } else {
        a.fit(x + 6, top, w - 12, n, fg, text);
    }
    if !cmd.is_empty() {
        a.action(b, cmd);
    }
}

/// Explicit cap, including authored newlines. Last line retains an ellipsis if needed.
pub(super) fn lines(a: &mut Art, [x, y, w, h]: Box4, n: i32, c: u32, text: &str) {
    let limit = ((h + 6) / (n + 6)).max(1) as usize;
    let mut rows = vec![String::new()];
    let mut width = 0;
    for ch in text.chars() {
        let dx = a.width(ch.encode_utf8(&mut [0; 4]), n, 0);
        if ch == '\n' || width + dx > w {
            if rows.len() >= limit {
                let last = rows.last_mut().unwrap();
                while !last.is_empty() && a.width(last, n, 0) > w - n {
                    last.pop();
                }
                last.push('…');
                break;
            }
            rows.push(String::new());
            width = 0;
        }
        if ch != '\n' {
            width += dx;
            rows.last_mut().unwrap().push(ch);
        }
    }
    for (i, row) in rows.iter().enumerate() {
        a.text(x, y + i as i32 * (n + 6), n, c, row);
    }
}
