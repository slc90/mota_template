//! 塔门、钟楼和远行的两条镜头路线。场景以塔门落脚点为原点。
mod tower;
mod travelers;
use crate::art::{Frame, H, W, mix};
use mota_cutscene::progress;

impl Frame<'_> {
    pub fn dawn(&mut self, t: f32, length: f32, bell: bool) {
        let pan = progress(t, 2.4, 3.3);
        let rise = if bell { pan } else { 0. };
        let road = if bell { 0. } else { progress(t, 2.2, 6.6) };
        let x = 111 + (55. * rise - 197. * road) as i32;
        let y = 174 + (242. * rise) as i32;
        self.sky(t, rise, road);
        self.hills(x, y);
        self.tower(x, y, t);
        self.traveler(x - 16, y + 2, 0., true, bell, t);
        let steps = (t - 1.45).max(0.);
        let distance = (steps * 40.) as i32;
        self.traveler(
            x + 19 + distance,
            y + 5 + distance / 11,
            steps,
            false,
            !bell,
            t,
        );
        self.mist(t, road);
        if bell && t > 5.85 {
            self.flock(t - 5.85);
        }
        let alpha = progress(t, 0., 0.45);
        let out = 1. - progress(t, length - 0.65, 0.65);
        for p in self.0.as_chunks_mut::<4>().0 {
            p[3] = (255. * alpha) as u8;
            if out < 1. {
                for c in &mut p[..3] {
                    *c = (*c as f32 * out) as u8;
                }
            }
        }
    }

    fn sky(&mut self, t: f32, rise: f32, road: f32) {
        let sun = 309 - (road * 24.) as i32;
        let sy = 92 + (rise * 22. - t * 2.2) as i32;
        for v in 0..H {
            let p = v as f32 / 166.;
            let c = if p < 0.58 {
                mix(0x50548d, 0xffaa87, p / 0.58)
            } else {
                mix(0xffaa87, 0xffebad, (p - 0.58) / 0.42)
            };
            self.rect(0, v, W, 1, c);
        }
        // 低空云带有不同的漂移速度。
        for n in 0..34 {
            let u = (n * 137 + (t * (2 + n % 4) as f32 - road * 38. + 50.) as i32) % 530 - 80;
            let v = (n * 29) % 121 + 8 + (rise * 15.) as i32;
            self.rect(
                u,
                v,
                14 + n * 19 % 66,
                1,
                if v > 60 { 0xffd5a0 } else { 0xb687a0 },
            );
            self.rect(u + 10, v - 2, 6 + n % 20, 1, 0xf3ac9a);
        }
        for (r, color) in [
            (33, 0xffc584),
            (28, 0xffda86),
            (23, 0xffefb0),
            (21, 0xfff7ce),
        ] {
            self.disc(sun, sy, r, color)
        }
        self.rect(sun - 56, sy + 12, 48, 1, 0xffe099);
        self.rect(sun + 6, sy + 16, 62, 2, 0xffdd98);
        for (k, c) in [(0., 0xc48390), (1., 0x976d88), (2., 0x61577b)] {
            for u in 0..W {
                let a = u as f32 + road * (22. + k * 33.) + k * 119.;
                let v = 132.
                    + k * 16.
                    + rise * (44. + k * 27.)
                    + 18. * (a * 0.028).sin()
                    + 5. * (a * 0.091).sin()
                    + 2. * (a * 0.41).cos();
                self.rect(u, v as i32, 1, H, c);
            }
        }
    }

    fn hills(&mut self, x: i32, y: i32) {
        for u in 0..W {
            let dx = u - x;
            let v = y + 5 + dx / 11;
            self.rect(u, v - 10, 1, 96, 0x393954);
            self.rect(u, v - 4, 1, 22, 0xa56c6e);
            self.rect(u, v - 4, 1, 2, 0xe39971);
            self.rect(u, v + (dx * 51).rem_euclid(13), 2, 1, 0xc3816a);
            self.rect(u, v + 18 + (dx * 31).rem_euclid(9), 1, 80, 0x20243f);
        }
        for n in 0..39 {
            let u = x - 150 + n * 16;
            if (x - 57..x + 68).contains(&u) {
                continue;
            }
            let v = y - 6 + (u - x) / 11;
            let h = 10 + (n * 41) % 34;
            for j in 0..h {
                let r = (j % 9 + j / 4) / 2;
                self.rect(u - r, v - h + j, 2 * r + 1, 1, 0x333453);
            }
        }
        for n in 0..80 {
            let u = x - 166 + n * 8;
            let v = y + 27 + (u - x) / 11;
            self.rect(u, v, 1, 13, 0x24213a);
            self.disc(u, v, 1, if n % 3 == 1 { 0xf8bf75 } else { 0xc47067 });
        }
    }

    fn mist(&mut self, t: f32, road: f32) {
        let blanket = 0.93 * (1. - progress(t, 0., 1.85));
        for y in 0..H {
            for x in 0..W {
                let i = ((y * W + x) * 4) as usize;
                let a = (x as f32 + t * 23.) * 0.035;
                let height = y as f32 + 6. * a.sin() + 4. * (a * 1.8).cos();
                let fog = 0.09
                    + 0.34 * progress(height, 145., 64.)
                    + road * 0.47 * (1. - progress(x as f32, 0., 230.));
                let m = blanket + (1. - blanket) * fog * (0.7 + 0.3 * (height * 0.085).sin());
                for (v, light) in self.0[i..i + 3].iter_mut().zip([255., 221., 189.]) {
                    *v = (*v as f32 * (1. - m) + light * m) as u8;
                }
            }
        }
    }
    fn flock(&mut self, t: f32) {
        for n in 0..11 {
            let time = t - 0.12 * n as f32;
            if time <= 0. {
                continue;
            }
            let x = 207 + (time * (49. + (n % 5) as f32 * 9.)) as i32;
            let y = 117 - (time * 19. + time.sqrt() * (7. * (n % 6) as f32)) as i32 + n % 4 * 4;
            let flap = (time * 11. + n as f32).sin();
            self.rect(x - 1, y, 3, 1, 0x34253d);
            for dx in 1..6 {
                let dy = (flap * dx as f32 * 0.82) as i32;
                for side in [-1, 1] {
                    self.rect(x + side * dx, y + dy, 1, 2, 0x34253d);
                }
            }
        }
    }
}
