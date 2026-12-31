use bevy::prelude::*;
use mota_cutscene::progress;

pub const W: i32 = 400;
pub const H: i32 = 240;
pub struct Frame<'a>(pub &'a mut [u8]);

pub fn mix(a: u32, b: u32, f: f32) -> u32 {
    let blend = |s: u32| {
        let x = ((a >> s) & 255) as f32;
        let y = ((b >> s) & 255) as f32;
        ((x + (y - x) * f.clamp(0., 1.)) as u32) << s
    };
    blend(16) | blend(8) | blend(0)
}

impl Frame<'_> {
    pub fn fill(&mut self, color: Color) {
        let pixel = color.to_srgba().to_u8_array();
        for p in self.0.as_chunks_mut::<4>().0 {
            p.copy_from_slice(&pixel)
        }
    }
    pub fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) {
        let x0 = x.clamp(0, W);
        let x1 = (x + w).clamp(0, W);
        if x1 <= x0 {
            return;
        }
        let pixel = [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255];
        for row in y.max(0)..(y + h).min(H) {
            let start = ((row * W + x0) * 4) as usize;
            for p in self.0[start..start + ((x1 - x0) * 4) as usize]
                .as_chunks_mut::<4>()
                .0
            {
                p.copy_from_slice(&pixel)
            }
        }
    }
    pub fn disc(&mut self, x: i32, y: i32, r: i32, c: u32) {
        for dy in -r..=r {
            let dx = ((r * r - dy * dy) as f32).sqrt() as i32;
            self.rect(x - dx, y + dy, 2 * dx + 1, 1, c);
        }
    }
    pub fn star(&mut self, x: i32, y: i32, r: i32, c: u32) {
        self.rect(x - r, y, 2 * r + 1, 1, c);
        self.rect(x, y - r, 1, 2 * r + 1, c);
    }
    pub fn night(&mut self, t: f32, duration: f32) {
        for y in 0..H {
            self.rect(
                0,
                y,
                W,
                1,
                mix(0x070d22, 0x28416a, (y as f32 / 240.).powi(2)),
            );
        }
        for n in 0..186 {
            let x = (n * 137 + n * n * 17) % 400;
            let y = (n * 733 + n * n * 5) % 190;
            if (96..144).contains(&y) {
                continue;
            }
            let a = 0.42 + 0.32 * (n as f32 + 1.6 * t).sin();
            self.star(
                x,
                y,
                if n % 13 == 0 { 1 } else { 0 },
                mix(0x182748, 0xffeabd, a),
            );
        }
        for (r, c) in [
            (34, 0x141e39),
            (28, 0x192540),
            (23, 0x212e49),
            (18, 0xffdc91),
            (16, 0xffecb6),
        ] {
            self.disc(200, 55, r, c);
        }
        for n in 0..12 {
            let x = (n * 87 + (t * (n % 3 + 1) as f32) as i32) % 480 - 40;
            let y = 65 + (n * 73) % 23;
            self.rect(x, y, 27 + n * 2, 1, 0x324160);
            self.rect(x + 8, y - 2, 12, 1, 0x283551);
        }
        for x in 0..W {
            let u = x as f32;
            for (k, c) in [(0., 0x1a2845), (1., 0x111c34), (2., 0x0b132a)] {
                let top = 180.
                    + 16. * k
                    + 10. * (0.045 * u + 2. * k).sin()
                    + 5. * (0.13 * u + k).cos()
                    + ((x * 47) % 5) as f32;
                self.rect(x, top as i32, 1, 65, c);
            }
        }
        for (x, y, r) in [
            (112, 204, 9),
            (278, 207, 10),
            (143, 189, 13),
            (244, 190, 12),
            (174, 201, 10),
            (221, 201, 9),
            (200, 165, 14),
        ] {
            self.rect(x - r, y, 2 * r + 1, 82, 0x080f22);
            self.rect(x - r - 2, y, 2 * r + 5, 2, 0x435170);
            for dx in [-r, 0, r] {
                self.rect(x + dx - 2, y - 4, 5, 4, 0x435170)
            }
            for dx in [-5, 5] {
                self.rect(x + dx - 1, y + 9, 2, 5, 0xf4b563);
            }
        }
        for y in [102, 138] {
            self.rect(164, y, 73, 1, 0x816840);
            self.star(200, y, 2, 0xffd07f);
            for x in [160, 240] {
                self.rect(x, y, 1, 1, 0xf3c481);
            }
        }
        let alpha = (255. * progress(t, 0., 0.65)) as u8;
        let fade = 1. - progress(t, duration - 0.7, 0.7);
        for p in self.0.as_chunks_mut::<4>().0 {
            p[3] = alpha;
            if fade < 1. {
                for v in &mut p[..3] {
                    *v = (*v as f32 * fade) as u8;
                }
            }
        }
    }
}
