//! A night shift at the post office. Coordinates always refer to the native canvas.
use crate::model::*;
use mota::paint::{Art, Box4, H, W, blend, inside};
use press::*;

mod desk;
mod map;
mod menus;
mod pages;
mod press;

/// The host uses the same rectangle for captured pointer drags, including the end stops.
pub const SCRUB: Box4 = [40, 708, 1200, 26];

pub fn draw(a: &mut Art, v: &Screen, tick: usize) {
    a.reset(tick);
    match v.page {
        Page::Title => menus::title(a, v, tick),
        Page::Play | Page::Time => {
            a.rect([0, 0, W, H], NIGHT);
            desk::header(a, v);
            desk::manifest(a, v);
            map::board(a, v, tick);
            if v.page == Page::Time {
                pages::replay(a, v);
            } else {
                desk::order(a, v);
                desk::footer(a, v);
            }
        }
        page => {
            a.sky();
            a.shade([0, 0, W, H], NIGHT, 172);
            match page {
                Page::Pause => menus::pause(a, v),
                Page::End => menus::end(a, v),
                Page::Help => pages::help(a),
                _ => pages::reader(a, v),
            }
        }
    }
    if !v.notice.is_empty() {
        let y = match v.page {
            Page::Time | Page::Play => 643,
            _ => 750,
        };
        let w = (a.width(&v.notice, 17, 0) + 58).clamp(220, 682);
        let x = if matches!(v.page, Page::Time | Page::Play) {
            606 - w / 2
        } else {
            (W - w) / 2
        };
        slab(a, [x, y, w, 38], NIGHT, HONEY);
        a.gem(x + 17, y + 19, 5, HONEY);
        a.fit(x + 32, y + 9, w - 44, 17, LETTER, &v.notice);
    }
}
