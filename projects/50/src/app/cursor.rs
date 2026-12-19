use super::*;
use crate::model::{delta, inside};

impl Game {
    pub(super) fn open_cursor(&mut self) {
        self.opening(Panel::Cursor);
        let (x, y) = self.map_cursor.unwrap_or_else(|| self.h.state().pos());
        self.map_cursor = Some((x.clamp(1, 11), y.clamp(1, 11)));
    }

    pub(super) fn cursor_input(&mut self, cmd: &str) {
        let Some((x, y)) = self.map_cursor else {
            return;
        };
        match cmd {
            "back" | "book" => return self.resume(),
            "left" | "right" | "up" | "down" => {
                let (dx, dy) = delta(cmd);
                self.map_cursor = Some(((x + dx).clamp(1, 11), (y + dy).clamp(1, 11)));
                return;
            }
            "ok" | "cursor" | "wait" => {}
            _ => {
                let Some((u, v)) = cmd.strip_prefix("map:").and_then(|p| p.split_once(':')) else {
                    return;
                };
                let (Ok(u), Ok(v)) = (u.parse(), v.parse()) else {
                    return;
                };
                if (u, v) != (x, y) {
                    if inside(u, v) {
                        self.map_cursor = Some((u, v));
                    }
                    return;
                }
            }
        }
        self.resume();
        self.field(&format!("map:{x}:{y}"));
    }

    pub(super) fn draw_cursor(&self, a: &mut Art) {
        a.hits.retain(|(_, cmd)| cmd.starts_with("map:"));
        let Some((x, y)) = self.map_cursor else {
            return;
        };
        let (left, top) = (MAP_X + 32 * (x - 1), MAP_Y + 32 * (y - 1));
        for i in 0..4 {
            let size = 32 - 2 * i;
            a.border([left + i, top + i, size, size], dialog::YELLOW);
        }
    }
}
