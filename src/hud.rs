use crate::{
    art::*,
    board::{cell, info},
    game::Game,
    run::coord,
};

impl Art {
    pub fn button(&mut self, b: Box4, caption: &str, key: &str, action: &str, active: bool) {
        let [x, y, w, h] = b;
        let hover = inside(b, self.pointer) && action.parse::<usize>().is_err();
        let bright = active || hover;
        let color = if bright { GOLD } else { PAPER };
        self.rect(b, if bright { 0x3c3040 } else { 0x222641 });
        self.border(b, if bright { GOLD } else { LINE });
        if bright {
            self.rect([x, y, 3, h], GOLD)
        }
        if !key.is_empty() {
            self.bold(
                x + 12,
                y + (h - 15) / 2,
                14,
                if bright { GOLD } else { FAINT },
                key,
            );
        }
        self.center(
            x + w / 2 + if key.is_empty() { 0 } else { 12 },
            y + (h - 18) / 2,
            17,
            color,
            caption,
        );
        self.action(b, action);
    }
    pub(crate) fn band(&mut self, x: i32, y: i32, title: &str) {
        self.gem(x + 4, y + 9, 4, GOLD);
        self.bold(x + 18, y, 16, GOLD, title);
        let w = self.width(title, 16, 1);
        self.rect([x + 32 + w, y + 9, 162 - w, 1], LINE);
    }
    pub(crate) fn floor_info(&mut self, g: &Game, n: usize) {
        let room = &g.tower.floors[n];
        let color = [GOLD, MINT, 0xf9a5cf][room.zone];
        self.panel([22, 38, 226, 125]);
        self.bold(
            40,
            56,
            15,
            color,
            &format!(
                "第 {} 幕    /    {}",
                ["一", "二", "三"][room.zone],
                g.tower.book.chapters[room.zone]
            ),
        );
        self.label(38, 83, 43, PAPER, 1, &format!("{:02}", n + 1));
        self.bold(98, 106, 18, color, "F");
        self.right(232, 102, 20, PAPER, &room.name);
        self.rect([40, 141, 190, 3], LINE);
        self.rect(
            [
                40,
                141,
                190 * (n + 1) as i32 / g.tower.floors.len() as i32,
                3,
            ],
            color,
        );
    }
    pub fn play_hud(&mut self, g: &Game) {
        let f = g.run.floor;
        let h = &g.run.hero;
        self.floor_info(g, f);
        self.panel([22, 181, 226, 280]);
        self.actor(0, 37, 195, 64);
        self.bold(119, 203, 21, PAPER, "执灯人");
        self.text(119, 233, 14, FAINT, "灯火未熄");
        self.rect([40, 270, 190, 1], LINE);
        for (k, (id, s, v, col)) in [
            (17, "生命", h.hp, ROSE),
            (21, "攻击", h.atk, GOLD),
            (22, "防御", h.def, BLUE),
            (30, "金币", h.gold, GOLD),
        ]
        .iter()
        .enumerate()
        {
            let y = 287 + k as i32 * 42;
            self.icon(*id, 39, y, 29);
            self.text(80, y + 5, 17, FAINT, s);
            self.right(228, y, 24, *col, &v.to_string());
        }
        self.panel([22, 479, 226, 282]);
        self.band(39, 497, "钥匙");
        for (k, col) in [GOLD, BLUE, ROSE].iter().enumerate() {
            let x = 40 + k as i32 * 68;
            self.icon(14 + k, x, 531, 30);
            self.bold(x + 35, 534, 20, *col, &h.keys[k].to_string());
        }
        self.band(39, 583, "行囊");
        for (k, (id, v)) in [(21, h.sword), (22, h.shield), (28, h.pick), (29, h.bread)]
            .iter()
            .enumerate()
        {
            let x = 40 + (k as i32 % 2) * 101;
            let y = 618 + (k as i32 / 2) * 41;
            self.icon(*id, x, y, 32);
            self.text(x + 39, y + 7, 17, PAPER, &format!("× {v}"));
        }
        self.button([39, 704, 192, 40], "吃面包  +160", "H", "eat", false);
        self.panel([1022, 38, 236, 180]);
        self.band(1040, 57, &g.tower.book.finale.relic);
        self.right(
            1240,
            88,
            18,
            GOLD,
            &format!("{} / {}", h.bell, g.tower.bells()),
        );
        for id in 0..g.tower.bells().min(3) {
            let x = 1038 + id * 42;
            self.icon(23, x, 80, 38);
            if h.bell <= id {
                self.shade([x, 80, 38, 38], PANEL, 185)
            }
        }
        self.wrap(1040, 129, 201, 15, PAPER, &g.room().hint);
        self.panel([1022, 235, 236, 180]);
        let hover = cell(self.pointer);
        if let Some(i) = hover.filter(|&j| g.run.grid()[j] != '.') {
            let c = g.run.grid()[i];
            let (name, desc) = info(g, f, c, false);
            self.sample(g, f, c, i, 1039, 251, 42);
            self.bold(1092, 261, 18, GOLD, &name);
            self.wrap(1040, 309, 207, 16, PAPER, &desc);
        } else {
            self.band(1040, 253, "塔中札记");
            let mut y = 289;
            for (k, s) in g.run.events.iter().take(2).enumerate() {
                if y > 362 {
                    break;
                }
                y = self.wrap(1040, y, 201, 15, if k == 0 { PAPER } else { FAINT }, s) + 8;
            }
        }
        self.panel([1022, 432, 236, 329]);
        self.band(1040, 451, "旅途");
        for (k, (name, key, act)) in [
            ("怪物手册", "B", "book"),
            ("楼层跳跃", "F", "fly"),
            ("撤回一步", "Z", "undo"),
            ("手动存档", "F5", "save"),
            ("读取存档", "F9", "load"),
            ("菜单", "Esc", "back"),
        ]
        .iter()
        .enumerate()
        {
            self.button([1039, 486 + k as i32 * 44, 202, 37], name, key, act, false);
        }
        self.center(640,773,14,FAINT,"方向键 / WASD  移动      ·      点击寻路      ·      空格  脚下楼梯      ·      V  战损      ·      M  声音");
        self.center(
            133,
            773,
            14,
            FAINT,
            &format!("{}    /    {} 步", coord(g.run.pos), g.run.steps),
        );
        self.center(
            1140,
            773,
            14,
            FAINT,
            if g.muted {
                "已静音"
            } else {
                "D U S K B E L L"
            },
        );
    }
}
