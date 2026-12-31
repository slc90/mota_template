use crate::art::{Frame, mix};
use mota_cutscene::progress;

impl Frame<'_> {
    pub(super) fn tower(&mut self, x: i32, y: i32, t: f32) {
        // 石塔的砖缝与迎光侧。
        self.rect(x - 50, y - 265, 100, 265, 0x292842);
        for row in 0..33 {
            for col in 0..7 {
                let u = col * 16 - 7 * (row % 2);
                let color = mix(0x363251, 0x615071, (row * 13 + col * 7) as f32 % 9. / 14.);
                self.rect(
                    x - 50 + u.max(0),
                    y - 8 * row - 7,
                    15.min(100 - u + u.min(0)),
                    7,
                    if col >= 5 {
                        mix(color, 0xb97471, 0.5)
                    } else {
                        color
                    },
                );
            }
        }
        for dx in [-51, 41] {
            self.rect(x + dx, y - 268, 10, 268, 0x26223d);
            self.rect(x + dx + 7, y - 268, 3, 268, 0x8b5b66);
        }
        for dy in [0, 82, 159, 210, 265] {
            self.rect(x - 55, y - dy - 4, 110, 6, 0x302c45);
            self.rect(x - 55, y - dy - 6, 110, 2, 0xc78772);
        }
        for dy in [108, 184, 242] {
            for u in [-27, 0, 27] {
                self.rect(x + u - 4, y - dy - 14, 9, 19, 0x241b35);
                self.disc(x + u, y - dy - 14, 4, 0x241b35);
                self.rect(x + u - 1, y - dy - 14, 3, 13, 0xffbe66);
            }
        }
        for (r, c) in [(33, 0x886076), (30, 0x493b59), (26, 0x21192f)] {
            self.disc(x, y - 39, r, c);
            self.rect(x - r, y - 39, 2 * r + 1, 40, c);
        }
        for u in [-37, 37] {
            self.disc(x + u, y - 41, 5, 0xe47846);
            self.disc(x + u, y - 41, 3, 0xffdc79);
            self.rect(x + u - 1, y - 39, 3, 9, 0x3a2438);
        }
        let top = y - 340;
        for u in [-45, 34] {
            self.rect(x + u, top, 11, 77, 0x382a47);
            self.rect(x + u + 8, top, 3, 77, 0xd59270);
        }
        self.rect(x - 56, top, 112, 7, 0x372c47);
        for row in 0..44 {
            let dx = 4 + row * 5 / 4;
            self.rect(x - dx, top - 44 + row, 2 * dx, 1, 0x2c2946);
            self.rect(x + dx / 4, top - 44 + row, dx * 3 / 4, 1, 0x825067);
            if row % 7 == 0 {
                self.rect(x - dx, top - 44 + row, dx * 2, 1, 0x44334f)
            }
        }
        self.rect(x - 1, top - 56, 3, 14, 0x312443);
        self.disc(x, top - 57, 3, 0xffd372);
        self.bell(x, top + 6, t);
    }

    fn bell(&mut self, x: i32, y: i32, t: f32) {
        let time = (t - 5.42).max(0.);
        let angle = (time * 3.25).sin() * 0.41 * (-0.35 * time).exp();
        let (sin, cos) = angle.sin_cos();
        let light = progress(t, 4.6, 1.3);
        let clapper = angle + (time * 4.1).sin() * 0.16;
        self.disc(
            x + (clapper.sin() * 53.) as i32,
            y + (clapper.cos() * 53.) as i32,
            5,
            0xd38337,
        );
        for j in 0..54 {
            let r = match j {
                0..=7 => 4,
                8..=15 => j - 1,
                16..=38 => 14 + (j - 16) / 6,
                39..=48 => 17 + (j - 39) / 2,
                _ => 24,
            };
            for i in -r..=r {
                let u = x + (i as f32 * cos + j as f32 * sin).round() as i32;
                let v = y + (j as f32 * cos - i as f32 * sin).round() as i32;
                let c = if [15, 18, 40, 49, 52].contains(&j) {
                    0xffce6a
                } else if i > 6 && i < 11 {
                    0xffea92
                } else if i < -7 {
                    0x804128
                } else {
                    0xce7b37
                };
                self.rect(u, v, 2, 2, mix(0x664158, c, light));
            }
        }
    }
}
