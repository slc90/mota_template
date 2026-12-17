use crate::{art::*, game::Game};
impl Art {
    pub(crate) fn modal(&mut self, b: Box4, s: &str) {
        self.hits.clear();
        self.shade([0, 0, W, H], 0x070917, 170);
        self.panel(b);
        let [x, y, w, _] = b;
        self.center(x + w / 2, y + 24, 24, GOLD, s);
        self.rect([x + 32, y + 76, w - 64, 1], LINE);
        self.gem(x + w / 2, y + 76, 4, GOLD);
    }
    pub(crate) fn choices(&mut self, g: &Game, x: i32, y: i32, w: i32, spacing: i32) {
        for (i, s) in g.options().iter().enumerate() {
            self.button(
                [x, y + i as i32 * spacing, w, spacing - 9],
                s,
                &(i + 1).to_string(),
                &(i + 1).to_string(),
                g.cursor == i,
            );
        }
    }
    pub(crate) fn handbook(&mut self, g: &Game) {
        let data: Vec<_> = g
            .tower
            .book
            .enemies
            .iter()
            .filter(|(k, _)| g.run.grid().contains(k))
            .collect();
        let y = (H - 240 - data.len() as i32 * 62) / 2;
        self.modal([229, y, 822, H - 2 * y], "怪物手册   /   本层");
        for (x, name) in [
            (341, "敌人"),
            (469, "特性"),
            (561, "生命"),
            (639, "攻击"),
            (715, "防御"),
            (789, "金币"),
            (866, "回合"),
            (968, "损血"),
        ] {
            self.center(x, y + 99, 15, FAINT, name);
        }
        for (i, (_, e)) in data.iter().enumerate() {
            let top = y + 133 + i as i32 * 62;
            if i % 2 == 0 {
                self.rect([249, top, 782, 58], 0x20233e);
            }
            self.actor(e.1, 258, top + 5, 48);
            self.bold(318, top + 18, 17, PAPER, &e.0);
            self.center(469, top + 20, 15, GOLD, &e.6);
            for (x, val) in [(561, e.2), (639, e.3), (715, e.4), (789, e.5)] {
                self.center(x, top + 18, 17, PAPER, &val.to_string());
            }
            if let Some(b) = e.forecast(&g.run.hero) {
                self.center(866, top + 18, 17, FAINT, &b.rounds.to_string());
                self.center(
                    968,
                    top + 17,
                    19,
                    if b.loss == 0 {
                        MINT
                    } else if !b.safe {
                        ROSE
                    } else {
                        GOLD
                    },
                    &b.loss.to_string(),
                );
            } else {
                self.center(968, top + 18, 16, ROSE, "未破防");
            }
        }
        if data.is_empty() {
            self.center(640, y + 132, 18, MINT, "已清空这一层的敌人");
        }
        self.center(
            640,
            H - y - 75,
            15,
            FAINT,
            "先攻：敌人先手       魔法：无视防御       普通 / 首领：你先手",
        );
        self.button([550, H - y - 49, 180, 36], "返回", "B", "back", false);
    }
}
