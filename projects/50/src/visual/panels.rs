use super::{
    Art, Box4, Data, MAP, MAP_X as X, MAP_Y as Y, RgbaImage, State, Visual, WHITE, details, rounded,
};
use crate::{book, combat};
use serde_json::Value;

const ROWS: usize = 5;
const GRAY: u32 = 0xdddddd;
const GOLD: u32 = 0xffd700;

/// Stable ordering matters: equal damage and money preserve map order.
pub fn monsters(s: &State, d: &Data) -> Vec<String> {
    let mut list = Vec::new();
    for y in 1..=11 {
        for x in 1..=11 {
            let n = s.tile(s.f, x, y);
            let id = d.id(n);
            if d.class(n) == "enemys" && !list.contains(&id) {
                list.push(id);
            }
        }
    }
    list.sort_by_cached_key(|&id| {
        let cost = combat::damage(s, d, id);
        (cost.is_none(), cost, s.enemy(d, id)["money"].as_i64())
    });
    list.into_iter().map(str::to_owned).collect()
}

// Includes the temporary first strike applied by the 32F and 40F events.
fn attribute(enemy: &Value) -> (&'static str, u32) {
    match enemy["special"].as_i64() {
        Some(1) => ("先攻", 0xffcc33),
        Some(15) => ("领域", 0xc677dd),
        Some(16) => ("夹击", 0xbb99ee),
        _ => ("", WHITE),
    }
}

fn damage_text(s: &State, damage: Option<i64>) -> (String, u32) {
    match damage {
        None => ("不可攻击".into(), 0xff2222),
        Some(0) => ("无危险".into(), 0x11ff11),
        Some(n) if n >= s.hp => (n.to_string(), 0xff2222),
        Some(n) if n as i128 * 3 >= s.hp as i128 * 2 => (n.to_string(), 0xff9933),
        Some(n) => (n.to_string(), 0xffff00),
    }
}

impl Visual {
    /// Save slots include the hero, unlike the destination preview.
    pub fn thumbnail(&self, a: &mut Art, s: &State, d: &Data, f: usize, rect: Box4, tick: usize) {
        self.tiles(a, s, d, f, rect, tick);
        if s.f == f {
            self.actor(a, s, d, rect, (0, 0));
        }
    }

    pub fn fly(&self, a: &mut Art, s: &State, d: &Data, f: usize, tick: usize) {
        a.hits.clear();
        a.shade(MAP, 0, 217);
        a.center(X + 176, Y + 35, 28, WHITE, "楼层跳跃");
        a.center(X + 176, Y + 326, 15, WHITE, "返回游戏");
        a.action([X + 126, Y + 322, 101, 30], "back");
        a.text(X + 282, Y + 320, 10, 0xaaaaaa, "浏览地图时也");
        a.text(X + 282, Y + 332, 10, 0xaaaaaa, "可楼层跳跃！");
        let Some(floor) = d.floors.get(f) else {
            return;
        };
        let title = floor["title"].as_str().unwrap_or("");
        a.center(X + 292, Y + 198, 19, WHITE, title);

        // The original floor picker tests visitation, not whether the flight
        // will succeed. Stairs and the weaker wand's route are checked on OK.
        let available = |i: usize| {
            d.floors[i]["canFlyTo"] == true
                && (s.visited.contains(&i)
                    || (d.floors[i]["isHide"] != true && s.visited.range(i..).next().is_some()))
        };
        let arrow = |a: &mut Art, glyph, ys: [i32; 3]| {
            for y in ys {
                a.text(X + 282, Y + y - 17, 20, WHITE, glyph);
            }
        };
        if (f + 1..d.floors.len()).any(available) {
            arrow(a, "▲", [112, 119, 167]);
            a.action([X + 242, Y + 85, 101, 41], "next");
            a.action([X + 242, Y + 126, 101, 70], "up");
        }
        if (0..f).any(available) {
            arrow(a, "▼", [263, 311, 318]);
            a.action([X + 242, Y + 235, 101, 51], "down");
            a.action([X + 242, Y + 286, 101, 60], "prev");
        }
        let rect = [X + 20, Y + 100, 209, 209];
        a.border([X + 19, Y + 99, 211, 211], WHITE);
        if s.item("book") == 0 {
            self.tiles(a, s, d, f, rect, tick);
        } else {
            // Render annotations at native resolution before nearest sampling,
            // preserving the loaded fonts and avoiding any preview-state edits.
            let mut preview = s.clone();
            preview.f = f;
            let (w, h) = a.dimensions();
            // Art composites RGB onto an opaque frame, leaving alpha untouched.
            let layer = vec![255; a.pixels.len()];
            let previous = std::mem::replace(&mut a.pixels, layer);
            self.tiles(a, &preview, d, f, MAP, tick);
            details::draw(a, &preview, d, self.digits);
            let pixels = std::mem::replace(&mut a.pixels, previous);
            if let Some(image) = RgbaImage::from_raw(w as u32, h as u32, pixels) {
                a.blit(&image, MAP, rect);
            }
        }
        a.action([X + 20, Y + 100, 210, 210], "ok");
    }

    pub fn book(&self, a: &mut Art, s: &State, d: &Data, index: usize, tick: usize) {
        a.hits.clear();
        let list = monsters(s, d);
        let ground = &self.sheets["terrains"];
        for y in 0..11 {
            for x in 0..11 {
                a.blit(ground, [0, 0, 32, 32], [X + x * 32, Y + y * 32, 32, 32]);
            }
        }
        a.shade(MAP, 0, 153);
        a.action([X + 274, Y + 320, 78, 32], "back");
        if list.is_empty() {
            a.center(X + 176, Y + 145, 50, 0x999999, "本层无怪物");
            a.center(X + 306, Y + 326, 15, GRAY, "返回游戏");
            return;
        }
        let index = index.min(list.len() - 1);
        let page = index / ROWS;
        let pages = list.len().div_ceil(ROWS);
        let edge = |row: i32| Y + 12 + (row * 308 + 2) / 5;
        for (i, id) in list.iter().enumerate().skip(page * ROWS).take(ROWS) {
            let row = (i % ROWS) as i32;
            let y = edge(row);
            let height = edge(row + 1) - y;
            let enemy = s.enemy(d, id);
            let cy = y + height / 2;
            a.border([X + 21, cy - 22, 44, 44], GRAY);
            a.border([X + 22, cy - 21, 42, 42], GRAY);
            if matches!(id.as_str(), "magicDragon" | "octopus") {
                let sy = if id == "octopus" { 96 } else { 0 };
                let sx = (tick / 6 % 4) as i32 * 96;
                a.blit(&self.bosses, [sx, sy, 96, 96], [X + 13, cy - 30, 60, 60]);
            } else {
                for dy in [0, 32] {
                    for dx in [0, 32] {
                        let w = (40 - dx).min(32);
                        let h = (40 - dy).min(32);
                        a.blit(ground, [0, 0, w, h], [X + 23 + dx, cy - 20 + dy, w, h]);
                    }
                }
                self.icon(a, d, id, X + 27, cy - 16, 32, tick);
            }
            let name = enemy["name"].as_str().unwrap_or(id);
            let (special, color) = attribute(enemy);
            let size = if a.width(name, 17, 1) > 82 { 16 } else { 17 };
            a.center(
                X + 105,
                y + if special.is_empty() { 20 } else { 13 },
                size,
                GRAY,
                name,
            );
            if !special.is_empty() {
                a.center(X + 105, y + 37, 15, color, special);
            }

            let (critical, reduction) = book::critical(s, d, id).unwrap_or_default();
            let stat = |key: &str| enemy[key].as_i64().unwrap_or(0);
            for (x, offset, title, n) in [
                (146, 8, "生命", stat("hp")),
                (220, 8, "攻击", stat("atk")),
                (286, 8, "防御", stat("def")),
                (146, 26, "金币", stat("money")),
                (146, 44, "临界", critical),
                (220, 44, "减伤", reduction),
                (286, 44, "1防", book::defense(s, d, id)),
            ] {
                let text = n.to_string();
                let size = (34 * 13 / a.width(&text, 13, 1).max(1)).clamp(9, 13);
                a.text(X + x, y + offset, 13, GRAY, title);
                a.bold(X + x + 30, y + offset + (13 - size) / 2, size, GRAY, &text);
            }
            let (mut text, color) = damage_text(s, combat::damage(s, d, id));
            if enemy["notBomb"] == true {
                text.push_str("[b]");
            }
            a.center(X + 274, y + 26, 13, color, &text);
            if i == index {
                rounded(a, [X + 10, y + 1, 332, height], 10, GOLD, None);
            }
            a.action([X, y, 352, height], format!("monster:{i}"));
        }
        if pages > 1 {
            a.center(X + 176, Y + 328, 12, GRAY, &(page + 1).to_string());
            if page > 0 {
                a.center(X + 116, Y + 328, 12, GRAY, "上一页");
                a.action([X + 64, Y + 320, 80, 32], "prev");
            }
            if page + 1 < pages {
                a.center(X + 236, Y + 328, 12, GRAY, "下一页");
                a.action([X + 208, Y + 320, 66, 32], "next");
            }
        }
        a.center(X + 324, Y + 327, 13, GRAY, "返回游戏");
    }

    /// Drawn over the current page. The source dismisses on a click anywhere.
    pub fn monster_detail(&self, a: &mut Art, s: &State, d: &Data, id: &str) {
        a.hits.clear();
        let (w, h) = a.dimensions();
        a.action([0, 0, w, h], "back");
        let e = s.enemy(d, id);
        let (tag, color) = attribute(e);
        let description = match tag {
            "领域" => format!(
                "领域：经过怪物周围十字范围内1格时自动减生命{}点",
                e["value"]
            ),
            "夹击" => "夹击：经过两只相同的怪物中间，角色生命值变成一半".into(),
            "先攻" => "先攻：怪物首先攻击".into(),
            _ => "该怪物无特殊属性。".into(),
        };
        let mut test = s.clone();
        let mut table = Vec::new();
        let mut saved = 0;
        for _ in 0..8 {
            let Some((extra, gain)) = book::critical(&test, d, id) else {
                break;
            };
            if extra <= 0 {
                break;
            }
            test.atk += extra;
            saved += gain;
            table.push(format!("{}:{saved}", test.atk - s.atk));
            // After the first piercing hit, reductions use that first battle as baseline.
            if saved < 0 {
                saved = 0;
            }
        }
        let double = (id == "magicDragon" && s.item("knife") > 0)
            || (matches!(id, "zombie" | "zombieKnight" | "vampire") && s.item("cross") > 0);
        let hit = s.atk * if double { 2 } else { 1 } * if s.has("skill") { 2 } else { 1 }
            - e["def"].as_i64().unwrap_or(0);
        let turns = if hit > 0 {
            1 + (e["hp"].as_i64().unwrap_or(1) - 1) / hit
        } else {
            0
        };
        let table = serde_json::to_string(&table).unwrap_or_default();
        let text = format!("{description}\n\n战斗回合数：{turns}\n临界表：{table}");
        let mut lines = vec![String::new()];
        let mut width = 0;
        for ch in text.chars() {
            let advance = a.width(ch.encode_utf8(&mut [0; 4]), 16, 0);
            if ch == '\n' || width + advance > 294 {
                lines.push(String::new());
                width = 0;
            }
            if ch != '\n' {
                lines.last_mut().unwrap().push(ch);
                width += advance;
            }
        }
        let height = lines.len() as i32 * 24 + 58;
        let y = Y + (352 - height) / 2;
        a.shade([X + 10, y, 332, height], 0, 230);
        a.border([X + 9, y - 1, 334, height + 2], 0xcccccc);
        a.border([X + 10, y, 332, height], 0xcccccc);
        a.bold(X + 35, y + 10, 22, GOLD, e["name"].as_str().unwrap_or(id));
        for (i, line) in lines.iter().enumerate() {
            let top = y + 44 + i as i32 * 24;
            if ((i == 0 && !tag.is_empty())
                || line.starts_with("战斗回合数：")
                || line.starts_with("临界表："))
                && let Some((prefix, value)) = line.split_once('：')
            {
                let title = format!("{prefix}：");
                let dx = a.width(&title, 16, 1);
                a.bold(
                    X + 35,
                    top,
                    16,
                    if i == 0 { color } else { 0xff6a6a },
                    &title,
                );
                a.text(X + 35 + dx, top, 16, WHITE, value);
            } else {
                a.text(X + 35, top, 16, WHITE, line);
            }
        }
    }
}
