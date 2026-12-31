use crate::art::Frame;

impl Frame<'_> {
    pub(super) fn traveler(
        &mut self,
        x: i32,
        y: i32,
        walking: f32,
        guard: bool,
        armed: bool,
        t: f32,
    ) {
        let gait = (walking * 13.).sin();
        let stride = (gait * 5.) as i32;
        let y = y - (gait.abs() * 2.) as i32;
        self.rect(x - 10, y, 21, 2, 0x59374a);
        for side in [-1, 1] {
            let dx = side * (stride + 1);
            for i in 0..10 {
                self.rect(x + dx * i / 10 - 2, y - 11 + i, 4, 3, 0x272137);
            }
            self.rect(x + dx - 2, y - 2, 6, 3, 0x302135);
        }
        let cape = if guard { 0x752e43 } else { 0x244581 };
        for j in 0..16 {
            self.rect(
                x - 6 - j / 2 - (gait * j as f32 * 0.16) as i32,
                y - 23 + j,
                10 + j / 3,
                1,
                cape,
            );
        }
        self.rect(x - 5, y - 22, 11, 13, 0x353047);
        self.rect(x - 4, y - 22, 10, 8, 0x88708a);
        self.rect(x - 5, y - 13, 11, 2, 0xdda25c);
        self.rect(x - 5, y - 30, 11, 9, 0xf8b878);
        self.rect(x + 4, y - 26, 1, 2, 0x2a203a);
        let hair = if guard { 0x414159 } else { 0x6c392a };
        self.disc(x - 1, y - 29, 6, hair);
        self.rect(x - 7, y - 31, 14, 4, hair);
        self.rect(x - 7, y - 30, 4, 9, hair);
        self.rect(x - 6, y - 22, 13, 3, cape);
        if guard {
            self.rect(x - 8, y - 29, 16, 2, 0xc19b72);
            self.rect(x - 2, y - 38, 4, 8, 0xb44b40);
            self.rect(x + 10, y - 36, 2, 37, 0x54384a);
            self.star(x + 11, y - 37, 3, 0xf9d998);
        } else {
            self.rect(x + 2, y - 33, 4, 2, 0xe69548);
            self.rect(x - 9, y - 23, 4, 4, 0x558dc6);
        }
        if !armed && !guard {
            return;
        }
        for j in 0..15 {
            let dx = x + 3 - j;
            let dy = y - 12 + j / 2;
            self.rect(
                dx,
                dy,
                2,
                3,
                if armed && !guard { 0xc6ddec } else { 0x36263b },
            );
        }
        if armed {
            self.rect(x + 2, y - 14, 3, 6, 0xffbd4f);
            self.rect(x + 4, y - 14, 5, 2, 0x8d552c);
            let flash = if guard { t - 1.68 } else { t - 6.4 };
            let radius = (10. - flash.abs() * 20.) as i32;
            if radius > 0 {
                let (u, v) = if guard {
                    (x + 4, y - 13)
                } else {
                    (x - 10, y - 4)
                };
                self.star(u, v, radius, 0xfff7b9);
                self.disc(u, v, radius / 3, 0xffffe9);
            }
        }
    }
}
