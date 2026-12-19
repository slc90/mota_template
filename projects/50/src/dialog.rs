//! Native text boxes, using the original window skin, portraits and selectors.
use crate::{
    model::{Data, Prompt},
    visual::Visual,
};
use mota::paint::{Art, Box4, inside};

pub const WHITE: u32 = 0xffffff;
pub const YELLOW: u32 = 0xffd700;
pub const DIM: u32 = 0xc0bfd3;

fn speaker<'a>(d: &'a Data, raw: &'a str) -> (&'a str, &'a str, &'a str) {
    let Some((tag, rest)) = raw
        .strip_prefix("\t[")
        .and_then(|text| text.split_once(']'))
    else {
        return ("", "", raw);
    };
    let (title, icon) = if let Some((name, id)) = tag.split_once(',') {
        (name, id)
    } else if tag == "hero" {
        ("勇者", tag)
    } else if let Some(name) = d.enemies[tag]["name"].as_str() {
        (name, tag)
    } else if let Some(name) = d.maps[d.num(tag).to_string()]["name"].as_str() {
        (name, tag)
    } else {
        (tag, "")
    };
    (title, icon, rest)
}

fn lines(a: &mut Art, text: &str, size: i32, max: i32) -> Vec<String> {
    let mut out = Vec::new();
    let mut row = String::new();
    let mut w = 0;
    for c in text.chars() {
        let advance = a.width(c.encode_utf8(&mut [0; 4]), size, 0);
        if c == '\n' || w + advance > max {
            out.push(std::mem::take(&mut row));
            w = 0;
        }
        if c != '\n' {
            w += advance;
            row.push(c);
        }
    }
    if !row.is_empty() {
        out.push(row);
    }
    out
}

fn choice(
    v: &Visual,
    a: &mut Art,
    label: &str,
    rect: Box4,
    index: usize,
    selected: usize,
    size: i32,
) {
    let [x, y, w, h] = rect;
    let mut size = size;
    while size > 11 && a.width(label, size, 1) > w - 50 {
        size -= 1;
    }
    let width = a.width(label, size, 1);
    let left = x + (w - width) / 2;
    if index == selected {
        v.selector(a, [left - 5, y, width + 10, h]);
    }
    let color = if inside(rect, a.pointer) || index == selected {
        YELLOW
    } else {
        WHITE
    };
    a.bold(left, y + (h - size) / 2 - 1, size, color, label);
    a.action(rect, format!("pick:{index}"));
}

pub fn prompt(a: &mut Art, v: &Visual, d: &Data, prompt: &Prompt, cursor: usize, tick: usize) {
    let (name, id, body) = speaker(d, &prompt.text);
    let n = prompt.choices.len() as i32;
    let icon = if id.is_empty() { 0 } else { 44 };
    let title = if name.is_empty() { 0 } else { 25 };
    let row_height = if n > 9 {
        23
    } else if n > 6 {
        28
    } else {
        32
    };
    let choices = if n > 0 { n * row_height + 8 } else { 0 };
    let width = if body.is_empty() && icon == 0 {
        286
    } else {
        350
    };
    let mut size = 16;
    let (rows, h) = loop {
        let rows = lines(a, body, size, width - 32 - icon);
        let text_height = (title + rows.len() as i32 * (size + 6)).max(icon);
        let height = text_height + choices + 30;
        if height <= 354 || size <= 10 {
            break (rows, height);
        }
        size -= 1;
    };
    let x = 320 - width / 2;
    let y = if n > 0 { 200 - h / 2 } else { 374 - h };
    a.hits.clear();
    if n == 0 {
        a.action([0, 0, 640, 422], "ok");
    }
    v.skin(a, [x, y, width, h]);
    if !id.is_empty() {
        a.border([x + 13, y + 15, 36, 36], WHITE);
        v.icon(a, d, id, x + 15, y + 17, 32, tick);
    }
    let left = x + 16 + icon;
    if title > 0 {
        a.bold(left, y + 12, 17, YELLOW, name);
    }
    for (i, row) in rows.iter().enumerate() {
        a.text(
            left,
            y + 14 + title + i as i32 * (size + 6),
            size,
            WHITE,
            row,
        );
    }
    if n == 0 {
        if tick % 30 < 22 {
            a.text(x + width - 27, y + h - 22, 12, WHITE, "▼");
        }
    } else {
        for (i, label) in prompt.choices.iter().enumerate() {
            let y = y + h - 14 - (n - i as i32) * row_height;
            choice(
                v,
                a,
                label,
                [x + 8, y, width - 16, row_height],
                i,
                cursor,
                16,
            );
        }
    }
}

pub fn menu(a: &mut Art, v: &Visual, title: &str, entries: &[String], cursor: usize) {
    let row = if entries.len() > 9 { 25 } else { 30 };
    let h = 64 + entries.len() as i32 * row;
    let y = 200 - h / 2;
    a.hits.clear();
    a.action([0, 0, 640, 422], "back");
    v.skin(a, [166, y, 308, h]);
    a.action([166, y, 308, h], "ignore");
    a.center(320, y + 15, 18, YELLOW, title);
    for (i, label) in entries.iter().enumerate() {
        choice(
            v,
            a,
            label,
            [174, y + 44 + i as i32 * row, 292, row],
            i,
            cursor,
            16,
        );
    }
}

pub fn button(a: &mut Art, rect: Box4, label: &str, action: &str) {
    let [x, y, w, h] = rect;
    let hover = inside(rect, a.pointer);
    a.shade(rect, 0, if hover { 85 } else { 40 });
    a.border(rect, if hover { YELLOW } else { 0x9390bc });
    a.center(
        x + w / 2,
        y + (h - 14) / 2 - 1,
        14,
        if hover { YELLOW } else { WHITE },
        label,
    );
    a.action(rect, action);
}
