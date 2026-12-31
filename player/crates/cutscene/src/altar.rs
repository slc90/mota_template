use crate::art::{Frame, W};
use mota_cutscene::progress;

impl Frame<'_> {
    /// 只遮罩地图，将光晕留在触发演出的方格上。
    pub fn altar(&mut self, x: i32, y: i32, t: f32, rising: bool) {
        self.0.fill(0);
        let light = if rising {
            1. - progress(t, 2.25, 0.65)
        } else {
            progress(t, 0., 0.6)
        };
        for v in 0..240 {
            for u in 80..320 {
                let d = ((u - x).pow(2) + (v - y + 12).pow(2)) as f32;
                let a = (light * (195. - 150. * (-d / 1500.).exp())) as u8;
                let i = ((v * W + u) * 4) as usize;
                self.0[i..i + 4].copy_from_slice(&[7, 9, 30, a]);
            }
        }
        let rise = if rising { progress(t, 0., 0.95) } else { 0. };
        let h = y - 6 - (rise * 18.) as i32;
        let burst = if rising { progress(t, 1.75, 0.92) } else { 0. };
        if rising || t > 0.23 {
            if burst < 0.06 {
                // 双面剑刃、护手与镶嵌蓝宝石的剑柄。
                self.rect(x - 2, h - 18, 5, 20, 0x162440);
                self.rect(x - 6, h - 2, 13, 4, 0x291832);
                self.rect(x - 1, h - 17, 3, 18, 0x80c6e9);
                self.rect(x - 1, h - 17, 1, 17, 0xffffff);
                self.rect(x, h - 19, 1, 18, 0xe4ffff);
                self.rect(x - 5, h - 1, 11, 2, 0xfcb341);
                for dx in [-5, 5] {
                    self.rect(x + dx, h - 2, 1, 2, 0xffed9d);
                }
                self.rect(x - 1, h, 3, 6, 0xb16b35);
                self.rect(x, h, 1, 6, 0xffcf69);
                self.star(x, h, 2, 0xffed91);
                self.disc(x, h, 1, 0x54e1ff);
                self.rect(x - 1, h + 5, 3, 1, 0xffef98);
                if rising && t > 0.85 {
                    let p = progress(t, 0.85, 0.79);
                    self.star(
                        x,
                        h - (p * 19.) as i32,
                        if p > 0.96 { 7 } else { 3 },
                        0xfffce2,
                    );
                }
            }
            for n in 0..32 {
                let angle = n as f32 * 2.4 + t;
                let d = 10. + (n % 9) as f32 + burst * 17.;
                let k = 1. - burst;
                let u = x + (angle.sin() * d * k) as i32;
                let v = y + ((angle.cos() * d * 1.22 + (h - y - 8) as f32) * k) as i32;
                if (rising || t > 0.05 * (n % 10) as f32) && burst < 1. {
                    self.star(
                        u,
                        v,
                        i32::from((angle * 3.).cos() > 0.93),
                        if n % 2 == 0 { 0xffc33a } else { 0xfff4b0 },
                    );
                }
            }
        }
    }
}
