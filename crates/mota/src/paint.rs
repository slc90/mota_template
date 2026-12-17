use ab_glyph::{Font, FontVec, PxScale, ScaleFont, point};
use bevy::prelude::Resource;
use image::RgbaImage;
use std::{collections::HashMap, fs};

pub const W: i32 = 1280;
pub const H: i32 = 800;
pub const PAPER: u32 = 0xffefd1;
pub const INK: u32 = 0x101326;
pub const GOLD: u32 = 0xffd08a;
pub const FAINT: u32 = 0xa5abc9;
pub const MINT: u32 = 0x7ce5cd;
pub const ROSE: u32 = 0xff887d;
pub const BLUE: u32 = 0x81c7ff;
pub const LINE: u32 = 0x454867;
pub const PANEL: u32 = 0x191c34;
pub const TRIM: u32 = 0x9d7654;
pub const X: i32 = 288;
pub const Y: i32 = 48;
pub type Box4 = [i32; 4];
pub fn inside([x, y, w, h]: Box4, (a, b): (i32, i32)) -> bool {
    a >= x && a < x + w && b >= y && b < y + h
}
pub fn blend(a: u32, b: u32, t: u32) -> u32 {
    let f = |s: u32| ((((a >> s) & 255) * (255 - t) + ((b >> s) & 255) * t) / 255) << s;
    f(16) | f(8) | f(0)
}
fn rgba(c: u32) -> [u8; 4] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]
}

struct Letter {
    dx: i32,
    dy: i32,
    w: i32,
    coverage: Vec<u8>,
    advance: i32,
}
#[derive(Resource)]
pub struct Art {
    portrait: Vec<u8>,
    pub pixels: Vec<u8>,
    pub hits: Vec<(Box4, String)>,
    pub pointer: (i32, i32),
    pub frame: usize,
    pub(crate) backdrop: Vec<u8>,
    layers: Vec<RgbaImage>,
    fonts: Vec<FontVec>,
    glyphs: HashMap<(char, i32, usize), Letter>,
}
impl Art {
    pub fn load(root: &std::path::Path) -> Result<Self, String> {
        let png = |name: &str| {
            image::open(root.join(format!("{name}.png")))
                .map(|i| i.into_rgba8())
                .map_err(|e| format!("{name}.png: {e}"))
        };
        let layers = vec![png("atlas")?];
        if layers[0].dimensions() != (1536, 64) {
            return Err("图集尺寸不匹配".into());
        }
        let sky = png("cover")?;
        let portrait = image::imageops::resize(
            &png("portrait")?,
            240,
            288,
            image::imageops::FilterType::Nearest,
        )
        .into_raw();
        let backdrop = image::imageops::resize(
            &sky,
            W as u32,
            H as u32,
            image::imageops::FilterType::Nearest,
        )
        .into_raw();
        let mut fonts = vec![];
        let fontdir = std::env::var("WINDIR").unwrap_or_else(|_| "C:/Windows".into());
        for face in ["msyh.ttc", "msyhbd.ttc", "simkai.ttf"] {
            let file = [
                root.join(face).to_string_lossy().into_owned(),
                format!("{fontdir}/Fonts/{face}"),
                format!("{fontdir}/Fonts/msyh.ttc"),
                root.join("font.ttf").to_string_lossy().into_owned(),
                "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc".into(),
            ]
            .into_iter()
            .find_map(|s| FontVec::try_from_vec(fs::read(s).ok()?).ok())
            .ok_or("请安装微软雅黑或提供 assets/font.ttf")?;
            fonts.push(file);
        }
        Ok(Self {
            portrait,
            pixels: backdrop.clone(),
            backdrop,
            layers,
            fonts,
            hits: vec![],
            frame: 0,
            pointer: (-1, -1),
            glyphs: HashMap::new(),
        })
    }
    pub fn sky(&mut self) {
        self.pixels.copy_from_slice(&self.backdrop)
    }
    pub fn hit(&self, p: (i32, i32)) -> Option<String> {
        self.hits
            .iter()
            .rev()
            .find(|(b, _)| inside(*b, p))
            .map(|(_, s)| s.clone())
    }
    pub fn action(&mut self, b: Box4, a: impl Into<String>) {
        self.hits.push((b, a.into()));
    }
    pub fn rect(&mut self, [x, y, w, h]: Box4, c: u32) {
        let from = x.max(0);
        let to = (x + w).min(W);
        if to <= from {
            return;
        }
        let color = rgba(c);
        for row in y.max(0)..(y + h).min(H) {
            for pixel in self.pixels[((row * W + from) * 4) as usize..((row * W + to) * 4) as usize]
                .chunks_exact_mut(4)
            {
                pixel.copy_from_slice(&color);
            }
        }
    }
    pub fn shade(&mut self, [x, y, w, h]: Box4, c: u32, a: u32) {
        let color = rgba(c);
        for row in y.max(0)..(y + h).min(H) {
            for col in x.max(0)..(x + w).min(W) {
                let k = ((row * W + col) * 4) as usize;
                for j in 0..3 {
                    self.pixels[k + j] =
                        ((self.pixels[k + j] as u32 * (255 - a) + color[j] as u32 * a) / 255) as u8;
                }
            }
        }
    }
    pub fn border(&mut self, [x, y, w, h]: Box4, c: u32) {
        self.rect([x, y, w, 1], c);
        self.rect([x, y + h - 1, w, 1], c);
        self.rect([x, y, 1, h], c);
        self.rect([x + w - 1, y, 1, h], c);
    }
    pub fn gem(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for t in -r..=r {
            let d = r - t.abs();
            self.rect([x - d, y + t, 2 * d + 1, 1], c);
        }
    }
    pub fn panel(&mut self, b: Box4) {
        let [x, y, w, h] = b;
        self.rect([x + 2, y + 4, w, h], 0x090b17);
        self.rect(b, PANEL);
        self.border(b, LINE);
        for (u, v) in [
            (x, y),
            (x + w - 1, y),
            (x, y + h - 1),
            (x + w - 1, y + h - 1),
        ] {
            self.gem(u, v, 2, TRIM)
        }
    }
    pub fn sprite(&mut self, _cast: bool, col: usize, row: usize, x: i32, y: i32, size: i32) {
        let sheet = &self.layers[0];
        if col >= sheet.width() as usize / 32 || row >= sheet.height() as usize / 32 {
            return;
        }
        for dy in 0..size {
            if !(0..H).contains(&(y + dy)) {
                continue;
            }
            let sy = (row * 32) as u32 + (dy * 32 / size) as u32;
            for dx in 0..size {
                if !(0..W).contains(&(x + dx)) {
                    continue;
                }
                let p = sheet
                    .get_pixel((col * 32) as u32 + (dx * 32 / size) as u32, sy)
                    .0;
                if p[3] > 127 {
                    let k = (((y + dy) * W + x + dx) * 4) as usize;
                    self.pixels[k..k + 4].copy_from_slice(&p);
                }
            }
        }
    }
    pub fn icon(&mut self, id: usize, x: i32, y: i32, size: i32) {
        self.sprite(false, id, self.frame, x, y, size)
    }
    pub fn actor(&mut self, id: usize, x: i32, y: i32, size: i32) {
        self.sprite(true, id, self.frame, x, y, size)
    }
    fn prepare(&mut self, ch: char, size: i32, face: usize) -> i32 {
        self.glyphs
            .entry((ch, size, face))
            .or_insert_with(|| {
                let font = &self.fonts[face];
                let scale = PxScale::from(
                    size as f32 * font.height_unscaled() / font.units_per_em().unwrap_or(1000.),
                );
                let scaled = font.as_scaled(scale);
                let id = scaled.glyph_id(ch);
                let mut shape = Letter {
                    dx: 0,
                    dy: 0,
                    w: 1,
                    coverage: vec![],
                    advance: scaled.h_advance(id).round() as i32,
                };
                let base = (scaled.ascent() - (scaled.height() - size as f32) / 2.).round();
                if let Some(out) =
                    font.outline_glyph(id.with_scale_and_position(scale, point(0., base)))
                {
                    let b = out.px_bounds();
                    shape.dx = b.min.x as i32;
                    shape.dy = b.min.y as i32;
                    shape.w = b.width() as i32;
                    shape.coverage = vec![0; (shape.w * b.height() as i32) as usize];
                    out.draw(|x, y, v| {
                        shape.coverage[y as usize * shape.w as usize + x as usize] =
                            (v * 255.) as u8
                    });
                }
                shape
            })
            .advance
    }
    pub fn width(&mut self, s: &str, size: i32, face: usize) -> i32 {
        s.chars().map(|ch| self.prepare(ch, size, face)).sum()
    }
    pub fn label(&mut self, mut x: i32, y: i32, size: i32, c: u32, face: usize, s: &str) {
        let color = rgba(c);
        for ch in s.chars() {
            self.prepare(ch, size, face);
            let shape = &self.glyphs[&(ch, size, face)];
            for (row, line) in shape.coverage.chunks(shape.w.max(1) as usize).enumerate() {
                let yy = y + row as i32 + shape.dy;
                if !(0..H).contains(&yy) {
                    continue;
                }
                for (col, &a) in line.iter().enumerate() {
                    let xx = x + col as i32 + shape.dx;
                    if a == 0 || !(0..W).contains(&xx) {
                        continue;
                    }
                    let k = ((yy * W + xx) * 4) as usize;
                    for j in 0..3 {
                        self.pixels[k + j] = ((color[j] as u32 * a as u32
                            + self.pixels[k + j] as u32 * (255 - a as u32))
                            / 255) as u8;
                    }
                }
            }
            x += shape.advance;
        }
    }
    pub fn text(&mut self, x: i32, y: i32, size: i32, c: u32, s: &str) {
        self.label(x, y, size, c, 0, s)
    }
    pub fn bold(&mut self, x: i32, y: i32, size: i32, c: u32, s: &str) {
        self.label(x, y, size, c, 1, s)
    }
    pub fn center(&mut self, x: i32, y: i32, size: i32, c: u32, s: &str) {
        let w = self.width(s, size, 1);
        self.bold(x - w / 2, y, size, c, s)
    }
    pub fn right(&mut self, x: i32, y: i32, size: i32, c: u32, s: &str) {
        let w = self.width(s, size, 1);
        self.bold(x - w, y, size, c, s)
    }
    pub fn wrap(&mut self, x: i32, mut y: i32, w: i32, size: i32, c: u32, s: &str) -> i32 {
        let mut line = String::new();
        let mut width = 0;
        for ch in s.chars() {
            let advance = self.prepare(ch, size, 0);
            if ch == '\n' || width + advance > w {
                self.text(x, y, size, c, &line);
                line.clear();
                width = 0;
                y += size + 8;
            }
            if ch != '\n' {
                width += advance;
                line.push(ch);
            }
        }
        self.text(x, y, size, c, &line);
        y + size + 8
    }
}

impl Art {
    pub fn portrait(&mut self, x: i32, y: i32) {
        for dy in 0..288 {
            for dx in 0..240 {
                if (0..W).contains(&(x + dx)) && (0..H).contains(&(y + dy)) {
                    let i = ((dy * 240 + dx) * 4) as usize;
                    let k = (((y + dy) * W + x + dx) * 4) as usize;
                    let a = self.portrait[i + 3] as u32;
                    if a > 0 {
                        for j in 0..3 {
                            self.pixels[k + j] = ((self.pixels[k + j] as u32 * (255 - a)
                                + self.portrait[i + j] as u32 * a)
                                / 255) as u8;
                        }
                    }
                }
            }
        }
    }
    pub fn fit(&mut self, x: i32, y: i32, w: i32, size: i32, c: u32, s: &str) {
        let mut n = size;
        while n > 13 && self.width(s, n, 0) > w {
            n -= 1
        }
        let mut t = s.to_string();
        if self.width(s, n, 0) > w {
            while !t.is_empty() && self.width(&t, n, 0) > w - n {
                t.pop();
            }
            t.push('…');
        }
        self.text(x, y, n, c, &t)
    }
    pub fn reset(&mut self, tick: usize) {
        self.frame = tick / 5 % 2;
        self.hits.clear();
        self.rect([0, 0, W, H], INK);
    }
}
