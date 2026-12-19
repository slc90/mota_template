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

fn composite(
    pixels: &mut [u8],
    (width, height): (i32, i32),
    img: &RgbaImage,
    [sx, sy, sw, sh]: Box4,
    [x, y, w, h]: Box4,
    cutout: bool,
) {
    if sw <= 0 || sh <= 0 || w <= 0 || h <= 0 {
        return;
    }
    // Keep sampling relative to the original destination, even after clipping.
    let sample = |p: i32, start: i32, len: i32, src: i32, span: i32| {
        let d = i64::from(p) - i64::from(start);
        i64::from(src)
            + if span == len {
                d
            } else {
                d * i64::from(span) / i64::from(len)
            }
    };
    for row in y.max(0)..y.saturating_add(h).min(height) {
        let v = sample(row, y, h, sy, sh);
        if !(0..i64::from(img.height())).contains(&v) {
            continue;
        }
        for col in x.max(0)..x.saturating_add(w).min(width) {
            let u = sample(col, x, w, sx, sw);
            if !(0..i64::from(img.width())).contains(&u) {
                continue;
            }
            let p = img.get_pixel(u as u32, v as u32).0;
            let k = ((row * width + col) * 4) as usize;
            let a = u32::from(p[3]);
            if cutout {
                // Legacy atlas tiles use binary coverage, not alpha blending.
                if a > 127 {
                    pixels[k..k + 4].copy_from_slice(&p);
                }
            } else if a == 255 {
                pixels[k..k + 3].copy_from_slice(&p[..3]);
            } else if a != 0 {
                for j in 0..3 {
                    pixels[k + j] =
                        ((pixels[k + j] as u32 * (255 - a) + p[j] as u32 * a) / 255) as u8;
                }
            }
        }
    }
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
    width: i32,
    height: i32,
    portrait: RgbaImage,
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
        );
        let backdrop = image::imageops::resize(
            &sky,
            W as u32,
            H as u32,
            image::imageops::FilterType::Nearest,
        )
        .into_raw();
        let mut art = Self::with_backdrop(root, W, H, backdrop)?;
        art.layers = layers;
        art.portrait = portrait;
        Ok(art)
    }

    /// An opaque canvas using the usual fonts, without any required images.
    pub fn blank(root: &std::path::Path, width: i32, height: i32) -> Result<Self, String> {
        // Byte offsets in the drawing primitives use signed coordinates.
        let area = i64::from(width) * i64::from(height);
        if width <= 0 || height <= 0 || area > i64::from(i32::MAX) / 4 {
            return Err("画布尺寸无效".into());
        }
        Self::with_backdrop(root, width, height, rgba(INK).repeat(area as usize))
    }

    fn with_backdrop(
        root: &std::path::Path,
        width: i32,
        height: i32,
        backdrop: Vec<u8>,
    ) -> Result<Self, String> {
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
            width,
            height,
            portrait: RgbaImage::default(),
            pixels: backdrop.clone(),
            backdrop,
            layers: vec![],
            fonts,
            hits: vec![],
            frame: 0,
            pointer: (-1, -1),
            glyphs: HashMap::new(),
        })
    }
    pub fn dimensions(&self) -> (i32, i32) {
        (self.width, self.height)
    }

    /// Register an optional project font without changing any existing face IDs.
    pub fn add_font(&mut self, font: FontVec) -> usize {
        let idx = self.fonts.len();
        self.fonts.push(font);
        idx
    }
    pub fn sky(&mut self) {
        self.pixels.copy_from_slice(&self.backdrop)
    }
    pub fn hit(&self, p: (i32, i32)) -> Option<String> {
        if !inside([0, 0, self.width, self.height], p) {
            return None;
        }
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
        let to = x.saturating_add(w).min(self.width);
        if to <= from {
            return;
        }
        let color = rgba(c);
        for row in y.max(0)..y.saturating_add(h).min(self.height) {
            let offset = row * self.width;
            for pixel in self.pixels[((offset + from) * 4) as usize..((offset + to) * 4) as usize]
                .chunks_exact_mut(4)
            {
                pixel.copy_from_slice(&color);
            }
        }
    }
    pub fn shade(&mut self, [x, y, w, h]: Box4, c: u32, a: u32) {
        let color = rgba(c);
        for row in y.max(0)..y.saturating_add(h).min(self.height) {
            for col in x.max(0)..x.saturating_add(w).min(self.width) {
                let k = ((row * self.width + col) * 4) as usize;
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
    /// Nearest-neighbor alpha blit. Both rectangles are `[x, y, width, height]`.
    pub fn blit(&mut self, img: &RgbaImage, src: Box4, dst: Box4) {
        composite(
            &mut self.pixels,
            (self.width, self.height),
            img,
            src,
            dst,
            false,
        );
    }
    pub fn sprite(&mut self, _cast: bool, col: usize, row: usize, x: i32, y: i32, size: i32) {
        let Some(sheet) = self.layers.first() else {
            return;
        };
        if col >= sheet.width() as usize / 32 || row >= sheet.height() as usize / 32 {
            return;
        }
        composite(
            &mut self.pixels,
            (self.width, self.height),
            sheet,
            [col as i32 * 32, row as i32 * 32, 32, 32],
            [x, y, size, size],
            true,
        );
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
                if !(0..self.height).contains(&yy) {
                    continue;
                }
                for (col, &a) in line.iter().enumerate() {
                    let xx = x + col as i32 + shape.dx;
                    if a == 0 || !(0..self.width).contains(&xx) {
                        continue;
                    }
                    let k = ((yy * self.width + xx) * 4) as usize;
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
        composite(
            &mut self.pixels,
            (self.width, self.height),
            &self.portrait,
            [0, 0, 240, 288],
            [x, y, 240, 288],
            false,
        );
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
        self.rect([0, 0, self.width, self.height], INK);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clipped_blit_preserves_sampling_and_blends_alpha() {
        let img =
            RgbaImage::from_raw(3, 1, vec![255, 0, 0, 255, 0, 255, 0, 128, 0, 0, 0, 0]).unwrap();
        let blue = rgba(0x0000ff);
        let mut pixels = blue.repeat(8);
        composite(
            &mut pixels,
            (4, 2),
            &img,
            [0, 0, 3, 1],
            [-1, 1, 6, 2],
            false,
        );
        assert_eq!(pixels[..16], blue.repeat(4));
        assert_eq!(pixels[16..20], rgba(0xff0000));
        assert_eq!(pixels[20..28], rgba(0x00807f).repeat(2));
        assert_eq!(pixels[28..], blue);
        composite(
            &mut pixels,
            (4, 2),
            &img,
            [-1, 0, 4, 1],
            [0, 0, 4, 1],
            false,
        );
        assert_eq!(pixels[..4], blue);
        assert_eq!(pixels[4..8], rgba(0xff0000));
    }

    #[test]
    fn blank_rejects_invalid_dimensions_before_loading_fonts() {
        let root = std::path::Path::new("");
        for (w, h) in [(0, 422), (640, -1), (i32::MAX, 2)] {
            assert!(Art::blank(root, w, h).is_err());
        }
    }
}
