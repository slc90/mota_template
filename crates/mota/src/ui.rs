//! Stateless presentation. Only the topmost page publishes hit targets.
use crate::{
    battle::{Report, forecast},
    controls::{Page, View},
    gear::Hero,
    paint::*,
    world::*,
};

mod board;
mod menus;
mod panels;
mod preview;

const DEEP: u32 = 0x091420;
const BASE: u32 = 0x101c2c;
const SLATE: u32 = 0x162e40;
const EDGE: u32 = 0x305568;
const GLASS: u32 = 0x368b99;
const LIGHT: u32 = 0x9de1d4;
const DIM: u32 = 0x97b6bf;
const BRASS: u32 = 0xce9653;
const SUN: u32 = 0xffd470;
const WHITE: u32 = 0xfff7df;
const CUT: u32 = 0xf34a32;

pub fn draw(a: &mut Art, p: &Project, r: &Run, v: &View, tick: usize) {
    match v.page {
        Page::Title => menus::title(a, p, v, tick),
        Page::End => menus::ending(a, p, r, v),
        page => {
            board::play(a, p, r, v, tick);
            if page != Page::Play {
                a.hits.clear();
                if page != Page::Time {
                    a.shade(
                        [0, 0, W, H],
                        DEEP,
                        if page == Page::Talk { 85 } else { 169 },
                    );
                }
            }
            match page {
                Page::Play => (),
                Page::Time => panels::time(a, p, r, v),
                Page::Bag | Page::Shop => preview::trade(a, p, r, v),
                Page::Book => preview::book(a, p, r, v),
                Page::Talk => menus::talk(a, p, r, v),
                Page::Help => menus::help(a, p),
                _ => menus::list(a, p, r, v),
            }
        }
    }
    if !v.notice.is_empty() {
        let w = (a.width(&v.notice, 17, 0) + 60).clamp(210, 728);
        let x = (W - w) / 2;
        let y = if v.page == Page::Play { 6 } else { 754 };
        a.rect([x, y, w, 36], DEEP);
        a.border([x, y, w, 36], BRASS);
        a.gem(x + 15, y + 18, 4, SUN);
        a.fit(x + 30, y + 8, w - 48, 17, SUN, &v.notice);
    }
}

fn frame(a: &mut Art, [x, y, w, h]: Box4) {
    a.rect([x + 4, y + 6, w, h], DEEP);
    a.rect([x, y, w, h], BASE);
    a.border([x, y, w, h], EDGE);
    a.rect([x + 2, y + 2, w - 4, 3], SLATE);
    for (u, sx) in [(x, 1), (x + w - 1, -1)] {
        for (v, sy) in [(y, 1), (y + h - 1, -1)] {
            a.rect([u.min(u + sx * 19), v, 20, 1], BRASS);
            a.rect([u, v.min(v + sy * 19), 1, 20], BRASS);
            a.gem(u + sx * 5, v + sy * 5, 2, BRASS);
            a.rect([u + sx * 5, v + sy * 5 - 1, 1, 1], WHITE);
        }
    }
}

fn heading(a: &mut Art, x: i32, y: i32, w: i32, label: &str) {
    a.gem(x + 5, y + 11, 5, BRASS);
    a.gem(x + 5, y + 11, 2, WHITE);
    a.bold(x + 20, y, 19, PAPER, label);
    let d = 34 + a.width(label, 19, 1);
    a.rect([x + d, y + 11, w - d, 1], EDGE);
    a.rect([x + w - 4, y + 10, 4, 3], GLASS);
}

fn button(a: &mut Art, b: Box4, cmd: &str, text: &str, on: bool) {
    let [x, y, w, h] = b;
    let hot = inside(b, a.pointer);
    a.rect(
        b,
        if hot {
            EDGE
        } else if on {
            0x174350
        } else {
            SLATE
        },
    );
    a.border(
        b,
        if hot {
            SUN
        } else if on {
            GLASS
        } else {
            EDGE
        },
    );
    let size = if h >= 39 { 17 } else { 15 };
    let c = if hot {
        SUN
    } else if on {
        LIGHT
    } else {
        PAPER
    };
    let top = y + (h - size) / 2 - 1;
    if a.width(text, size, 1) <= w - 8 {
        a.center(x + w / 2, top, size, c, text);
    } else {
        a.fit(x + 5, top, w - 10, size, c, text);
    }
    a.action(b, cmd);
}

fn row(a: &mut Art, b: Box4, i: usize, cur: usize, s: &str, icon: Option<u8>) {
    let [x, y, w, h] = b;
    let mid = y + h / 2;
    let hot = inside(b, a.pointer);
    let active = i == cur;
    a.rect(
        b,
        if active {
            0x235065
        } else if hot {
            EDGE
        } else {
            SLATE
        },
    );
    if active || hot {
        a.border(b, if active { BRASS } else { LIGHT });
    }
    if active {
        a.rect([x, y, 4, h], SUN);
        a.gem(x + w - 17, mid, 5, SUN);
        a.gem(x + w - 17, mid, 2, SLATE);
    }
    let size = (h / 2 - 1).clamp(15, 21);
    a.center(
        x + 24,
        mid - 9,
        15,
        if active { SUN } else { DIM },
        &format!("{:02}", i + 1),
    );
    let mut d = 48;
    if let Some(id) = icon {
        let n = (h - 4).min(44);
        a.actor(id as usize, x + d, mid - n / 2, n);
        d += n + 10;
    }
    a.fit(
        x + d,
        mid - size / 2 - 1,
        w - d - 30,
        size,
        if active { SUN } else { WHITE },
        s,
    );
    a.action(b, (i + 1).to_string());
}

// Keep authored paragraphs within their allocated space even with explicit breaks.
fn paragraph(a: &mut Art, [x, y, w, h]: Box4, size: i32, c: u32, s: &str) {
    for n in (13..=size).rev() {
        let mut lines = 1;
        let mut used = 0;
        let mut end = s.len();
        for (i, ch) in s.char_indices() {
            let d = a.width(ch.encode_utf8(&mut [0; 4]), n, 0);
            if ch == '\n' || used + d > w {
                lines += 1;
                if lines * (n + 8) - 8 > h {
                    end = i;
                    break;
                }
                used = 0;
            }
            if ch != '\n' {
                used += d;
            }
        }
        if end == s.len() {
            a.wrap(x, y, w, n, c, s);
            return;
        }
        if n == 13 {
            let mut clipped = s[..end].to_owned();
            while used > w - n {
                let Some(ch) = clipped.pop() else { break };
                used -= a.width(ch.encode_utf8(&mut [0; 4]), n, 0);
            }
            clipped.push('…');
            a.wrap(x, y, w, n, c, &clipped);
        }
    }
}
