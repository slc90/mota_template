//! Landscape renderer for the original 11×11 viewport (the stored maps are 13×13).
use crate::model::{Data, State, inside};
use ab_glyph::FontVec;
use image::RgbaImage;
use mota::paint::{Art, Box4};
use std::{collections::HashMap, path::Path};

mod details;
mod panels;
pub use panels::monsters;

pub const MAP_X: i32 = 125 + 18;
pub const MAP_Y: i32 = 24;
const MAP: Box4 = [MAP_X, MAP_Y, 352, 352];
const WHITE: u32 = 0xffffff;
const TOOLS: [(&str, i32); 6] = [
    ("keyboard", 13),
    ("autoload", 42),
    ("help", 40),
    ("save", 15),
    ("load", 16),
    ("settings", 17),
];

pub struct Visual {
    title: RgbaImage,
    panel: RgbaImage,
    skin: RgbaImage,
    hero: RgbaImage,
    bosses: RgbaImage,
    tools: RgbaImage,
    spark: RgbaImage,
    guide: RgbaImage,
    sheets: HashMap<&'static str, RgbaImage>,
    song: usize,
    logo: usize,
    digits: usize,
}

fn position(x: i32, y: i32) -> (i32, i32) {
    (MAP_X + (x - 1) * 32, MAP_Y + (y - 1) * 32)
}

// Floor both endpoints separately so even small previews have no tile seams.
fn cell([left, top, w, h]: Box4, x: i32, y: i32, span: i32) -> Box4 {
    let dx = (x - 1) * w / 11;
    let dy = (y - 1) * h / 11;
    [
        left + dx,
        top + dy,
        (x + span - 1) * w / 11 - dx,
        (y + span - 1) * h / 11 - dy,
    ]
}

impl Visual {
    pub fn load(root: &Path) -> Result<Self, String> {
        let load = |name: &str| {
            image::open(root.join(name))
                .map(|img| img.into_rgba8())
                .map_err(|err| format!("无法读取 {name}：{err}"))
        };
        let mut sheets = HashMap::new();
        for class in ["terrains", "animates", "enemys", "npcs", "items"] {
            sheets.insert(class, load(&format!("materials/{class}.png"))?);
        }
        Ok(Self {
            title: load("images/bg.jpg")?,
            panel: load("images/statusBackground.png")?,
            skin: load("images/winskin.png")?,
            hero: load("images/hero.png")?,
            bosses: load("images/dragon.png")?,
            tools: load("materials/icons.png")?,
            spark: load("images/85.png")?,
            guide: load("materials/keyboard.png")?,
            sheets,
            song: 1,
            logo: 2,
            digits: 1,
        })
    }

    /// Register the typefaces named by the original CSS / canvas if installed.
    /// The default Art faces also allow running without these Windows fonts.
    pub fn fonts(&mut self, a: &mut Art) {
        let Some(windows) = std::env::var_os("WINDIR") else {
            return;
        };
        let dir = Path::new(&windows).join("Fonts");
        let mut load = |name: &str, fallback| {
            std::fs::read(dir.join(name))
                .ok()
                .and_then(|bytes| FontVec::try_from_vec(bytes).ok())
                .map(|font| a.add_font(font))
                .unwrap_or(fallback)
        };
        self.song = load("simsun.ttc", 1);
        self.logo = load("STXINGKA.TTF", 2);
        self.digits = load("arialbd.ttf", 1);
    }

    pub(crate) fn door_frame(&self, a: &mut Art, d: &Data, id: &str, x: i32, y: i32, frame: i32) {
        if let Some(row) = d.icons["animates"][id].as_i64() {
            a.blit(
                &self.sheets["animates"],
                [frame.clamp(0, 3) * 32, row as i32 * 32, 32, 32],
                [x, y, 32, 32],
            );
        }
    }

    pub(crate) fn strike(&self, a: &mut Art, x: i32, y: i32) {
        a.blit(&self.tools, [0, 41 * 32, 32, 32], [x, y, 32, 32]);
    }

    pub(crate) fn spark(&self, a: &mut Art, x: i32, y: i32, angle: f32) {
        // Inverse nearest-neighbour rotation about the sprite's own center.
        // Four extra pixels per side keep the corners at 45°.
        let (sin, cos) = angle.sin_cos();
        let rotated = RgbaImage::from_fn(24, 24, |i, j| {
            let (u, v) = (i as f32 - 11.5, j as f32 - 11.5);
            let sx = (cos * u + sin * v + 8.).floor() as i32;
            let sy = (cos * v - sin * u + 8.).floor() as i32;
            if (0..16).contains(&sx) && (0..16).contains(&sy) {
                *self.spark.get_pixel(sx as u32, sy as u32)
            } else {
                image::Rgba([0; 4])
            }
        });
        a.blit(&rotated, [0, 0, 24, 24], [x - 4, y - 4, 24, 24]);
    }

    pub(crate) fn key_guide(&self, a: &mut Art) {
        a.hits.clear();
        a.rect(MAP, 0);
        a.blit(&self.guide, [0, 0, 416, 416], MAP);
        a.action([0, 0, 640, 422], "back");
        self.status_text(a, "原版按键图　按 H 或单击返回　游戏说明请点右下角帮助图标");
    }

    pub fn title(&self, a: &mut Art, selected: usize) {
        // startBackground is vertically fitted and horizontally centered by styles.css.
        a.blit(&self.title, [0, 0, 640, 400], [-18, 0, 676, 422]);
        let logo = "50层魔塔";
        let left = 320 - a.width(logo, 64, self.logo) / 2;
        for dx in 0..=1 {
            a.label(left + dx, 56, 64, WHITE, self.logo, logo);
        }
        rounded(a, [229, 236, 182, 154], 10, WHITE, Some(0x32369f));
        let buttons = [
            ("start", "开始游戏"),
            ("load", "载入游戏"),
            ("replay", "录像回放"),
        ];
        for (i, (action, label)) in buttons.into_iter().enumerate() {
            let y = 253 + i as i32 * 40;
            let rect = [256, y, 132, 40];
            if selected == i {
                rounded(a, rect, 6, 0xffd700, None);
            }
            self.center(a, 322, y + 8, 22, WHITE, label);
            a.action(rect, action);
        }
    }

    pub fn game(&self, a: &mut Art, s: &State, d: &Data, tick: usize, offset: (i32, i32)) {
        let frame = [0, 0, 640, 400];
        a.blit(&self.panel, frame, frame);
        self.tiles(a, s, d, s.f, MAP, tick);
        for y in 1..=11 {
            for x in 1..=11 {
                a.action(cell(MAP, x, y, 1), format!("map:{x}:{y}"));
            }
        }
        self.actor(a, s, d, MAP, offset);
        if s.item("book") > 0 {
            details::draw(a, s, d, self.digits);
        }
        self.hud(a, s, d);
    }

    fn tiles(&self, a: &mut Art, s: &State, d: &Data, f: usize, view: Box4, tick: usize) {
        let mut large = Vec::new();
        for y in 1..=11 {
            for x in 1..=11 {
                let rect = cell(view, x, y, 1);
                a.blit(&self.sheets["terrains"], [0, 0, 32, 32], rect);
                for n in [s.bg(f, x, y), s.tile(f, x, y), s.fg(f, x, y)] {
                    if n == 0 {
                        continue;
                    }
                    // getBlockInfo replaces editor-only markers and disguises secret walls.
                    let id = match d.id(n) {
                        "airwall" | "whiteWall2" | "flower" | "fire" => continue,
                        "unbreakableWall" => "yellowWall",
                        "fakeWall" | "fakeWall2" if !s.has("额外功能开关") => "yellowWall",
                        "magicDragon" | "octopus" => {
                            // The two 96px strips are anchored at the bottom center of the event.
                            let sy = if d.id(n) == "octopus" { 96 } else { 0 };
                            large.push((sy, cell(view, x - 1, y - 2, 3)));
                            continue;
                        }
                        id => id,
                    };
                    self.sprite(a, d, d.class(n), id, rect, tick);
                }
            }
        }
        // Draw after neighboring ground tiles to keep the full 3×3 footprint.
        for (sy, rect) in large {
            let sx = (tick / 6 % 4) as i32 * 96;
            a.blit(&self.bosses, [sx, sy, 96, 96], rect);
        }
    }

    fn actor(&self, a: &mut Art, s: &State, d: &Data, view: Box4, offset: (i32, i32)) {
        if inside(s.x, s.y) {
            let [px, py, w, h] = cell(view, s.x, s.y, 1);
            let dir = &d.icons["hero"][s.dir.as_str()];
            let pose = if offset == (0, 0) {
                "stop"
            } else if (s.x + s.y) % 2 == 0 {
                "leftFoot"
            } else {
                "rightFoot"
            };
            let row = dir["loc"].as_i64().unwrap_or(0) as i32;
            let col = dir[pose].as_i64().unwrap_or(0) as i32;
            a.blit(
                &self.hero,
                [col * 32, row * 32, 32, 32],
                [px + offset.0, py + offset.1, w, h],
            );
        }
    }

    fn sprite(&self, a: &mut Art, d: &Data, class: &str, id: &str, rect: Box4, tick: usize) {
        let Some(row) = d.icons[class][id].as_i64() else {
            return;
        };
        let Some(sheet) = self.sheets.get(class) else {
            return;
        };
        let frames = match class {
            "enemys" | "npcs" => 2,
            // Door and wall columns are opening frames, not ambient animation.
            "animates" if !id.ends_with("Door") && !id.contains("Wall") => 4,
            _ => 1,
        };
        let col = (tick / 6 % frames) as i32; // animateSpeed: 200ms, at 30 Hz
        a.blit(sheet, [col * 32, row as i32 * 32, 32, 32], rect);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn icon(&self, a: &mut Art, d: &Data, id: &str, x: i32, y: i32, size: i32, tick: usize) {
        let rect = [x, y, size, size];
        let id = if id == "woman" { "trader" } else { id };
        if id == "hero" {
            a.blit(&self.hero, [0, 0, 32, 32], rect);
        } else if let Some((_, row)) = TOOLS.iter().find(|(name, _)| *name == id) {
            a.blit(&self.tools, [0, row * 32, 32, 32], rect);
        } else {
            let class = match d.class(d.num(id)) {
                "" if d.icons["items"][id].is_number() => "items",
                "" if d.icons["terrains"][id].is_number() => "terrains",
                other => other,
            };
            self.sprite(a, d, class, id, rect, tick);
        }
    }

    fn bold(&self, a: &mut Art, x: i32, y: i32, size: i32, color: u32, text: &str) {
        a.label(x, y, size, color, self.song, text);
        // SimSun has no separate bold face; the browser synthesizes bold.
        if self.song != 1 {
            a.label(x + 1, y, size, color, self.song, text);
        }
    }

    fn center(&self, a: &mut Art, x: i32, y: i32, size: i32, color: u32, text: &str) {
        let left = x - a.width(text, size, self.song) / 2;
        self.bold(a, left, y, size, color, text);
    }

    fn hud(&self, a: &mut Art, s: &State, d: &Data) {
        let title = d.floors[s.f]["title"].as_str().unwrap_or("");
        self.center(a, 64, 48, 16, WHITE, title);
        for (i, v) in [s.hp, s.atk, s.def, s.money].into_iter().enumerate() {
            let text = v.to_string();
            let x = 110 - a.width(&text, 16, self.song);
            self.bold(a, x, 79 + i as i32 * 24, 16, WHITE, &text);
        }
        let items = [
            "book",
            "wand",
            "fly",
            "snow",
            "cross",
            "coin",
            "knife",
            "superPotion",
            "bigKey",
            "pickaxe",
            "earthquake",
            "bomb",
            "centerFly",
            "upFly",
            "downFly",
        ];
        for (i, action) in items.into_iter().enumerate() {
            let id = if action == "fly" && !s.has("fly") {
                "I333"
            } else {
                action
            };
            let count = s.item(id);
            if count <= 0 {
                continue;
            }
            let x = 13 + (i as i32 % 3) * 33;
            let y = 190 + (i as i32 / 3) * 32;
            self.icon(a, d, id, x, y, 32, 0);
            if id == "centerFly" || (d.items[id]["cls"] == "tools" && count > 1) {
                self.center(a, x + 25, y + 17, 12, WHITE, &count.to_string());
            }
            a.action([x, y, 33, 32], format!("item:{action}"));
        }
        for (flag, label, color, y) in [
            ("nowWeapon", "武 器", 0xff00ff, 45),
            ("nowShield", "防 具", 0x00ffff, 93),
        ] {
            self.center(a, 558, y + 2, 16, color, label);
            if let Some(id) = s.flag(flag).as_str().filter(|id| !id.is_empty()) {
                self.center(
                    a,
                    558,
                    y + 21,
                    16,
                    WHITE,
                    d.items[id]["name"].as_str().unwrap_or("无"),
                );
                self.icon(a, d, id, 594, y + 3, 32, 0);
            } else {
                self.center(a, 556, y + 22, 16, WHITE, "无");
            }
        }
        self.keys(a, s);
        if let (Some(mode @ 0..=1), Some(hp @ 0..=1)) =
            (s.flag("开启特性").as_i64(), s.flag("addhp").as_i64())
        {
            let name = if mode == 0 { "纯净版" } else { "特性版" };
            let suffix = if hp == 1 { "-疯狂加血" } else { "" };
            self.center(a, 576, 18, 12, WHITE, &format!("{name}{suffix}"));
        }
        for (i, (name, row)) in TOOLS.into_iter().enumerate() {
            let x = 524 + (i as i32 % 3) * 34;
            let y = 318 + (i as i32 / 3) * 34;
            a.blit(&self.tools, [0, row * 32, 32, 32], [x, y, 32, 32]);
            a.action([x, y, 34, 34], name);
        }
        if s.f == 1 && s.prompt.is_some() && s.flag("额外功能开关").is_null() {
            a.border([591, 317, 34, 34], 0xff0000);
            a.border([592, 318, 32, 32], 0xff0000);
        }
        self.status_text(a, &s.tip);
    }

    pub(crate) fn status_text(&self, a: &mut Art, text: &str) {
        a.rect([0, 400, 640, 22], 0);
        let text = if text.is_empty() {
            "<H>帮助     <S>保存游戏     <D>读取游戏     <N>重新开始"
        } else {
            text
        };
        let size = (12..=16)
            .rev()
            .find(|&p| a.width(text, p, self.song) <= 619);
        if let Some(p) = size {
            self.bold(a, 10, 402 + (16 - p) / 2, p, WHITE, text);
        } else {
            a.fit(7, 403, 626, 14, WHITE, text);
        }
    }

    fn keys(&self, a: &mut Art, s: &State) {
        let counts = ["yellowKey", "blueKey", "redKey"].map(|id| s.item(id));
        let draw = |a: &mut Art, i: usize, x, y| {
            let (sx, sy) = [(3, 16), (19, 0), (3, 0)][i];
            a.blit(&self.tools, [sx, 39 * 32 + sy, 10, 16], [x, y, 10, 16]);
        };
        if counts.into_iter().map(i128::from).sum::<i128>() > 18 {
            for (i, count) in counts.into_iter().enumerate() {
                let x = 524 + i as i32 * 32;
                draw(a, i, x, 156);
                self.bold(a, x + 10, 164, 14, WHITE, &count.to_string());
            }
        } else {
            let mut slot = 0;
            for (i, count) in counts.into_iter().enumerate().rev() {
                for _ in 0..count {
                    draw(a, i, 534 + slot % 6 * 15, 149 + slot / 6 * 20);
                    slot += 1;
                }
            }
        }
    }

    pub fn item_info(&self, a: &mut Art, d: &Data, id: &str) {
        let item = &d.items[id];
        self.icon(a, d, id, 594, 226, 32, 0);
        let name = item["name"].as_str().unwrap_or("");
        let x = 559 - a.width(name, 16, self.song) / 2;
        a.label(x, 233, 16, 0xd1ceff, self.song, name);
        a.wrap(
            525,
            258,
            102,
            10,
            0xd1ceff,
            item["text"].as_str().unwrap_or(""),
        );
    }

    pub fn skin(&self, a: &mut Art, [x, y, w, h]: Box4) {
        a.blit(&self.skin, [0, 0, 128, 128], [x + 2, y + 2, w - 4, h - 4]);
        // The source uses a 64px frame with 16px corners and repeated 32px edges.
        let mut stamp = |u, v, left, top, width, height| {
            a.blit(
                &self.skin,
                [u, v, width, height],
                [left, top, width, height],
            );
        };
        for (u, left) in [(128, x), (176, x + w - 16)] {
            for (v, top) in [(0, y), (48, y + h - 16)] {
                stamp(u, v, left, top, 16, 16);
            }
            for dy in (16..h - 16).step_by(32) {
                stamp(u, 16, left, y + dy, 16, 32.min(h - 16 - dy));
            }
        }
        for dx in (16..w - 16).step_by(32) {
            let len = 32.min(w - 16 - dx);
            stamp(144, 0, x + dx, y, len, 16);
            stamp(144, 48, x + dx, y + h - 16, len, 16);
        }
        stamp(160, 90, x + w / 2 - 8, y, 16, 6);
    }

    pub fn selector(&self, a: &mut Art, [x, y, w, h]: Box4) {
        for left in [x - 20, x + w - 4] {
            a.blit(
                &self.skin,
                [132, 68, 24, 24],
                [left, y + (h - 24) / 2, 24, 24],
            );
        }
    }
}

// CSS startButtonGroup / onChoice (two-pixel borders, 85% opacity).
fn rounded(a: &mut Art, [x, y, w, h]: Box4, r: i32, border: u32, fill: Option<u32>) {
    for row in 0..h {
        let d = (r - 1 - row.min(h - 1 - row)).max(0);
        let edge =
            |radius: i32| r - ((radius * radius - d * d).max(0) as f32).sqrt().round() as i32;
        let lo = edge(r);
        let hi = if d >= r - 2 { w / 2 } else { edge(r - 2) };
        for left in [x + lo, x + w - hi] {
            a.shade([left, y + row, hi - lo, 1], border, 217);
        }
        if let Some(color) = fill {
            a.shade([x + hi, y + row, w - hi * 2, 1], color, 217);
        }
    }
}
