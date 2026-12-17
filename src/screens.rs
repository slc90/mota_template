use crate::{
    art::*,
    game::{Game, Page::*},
};

impl Art {
    fn twilight(&mut self, ticks: usize) {
        self.sky();
        for i in 0..54 {
            let x = (i * 167 + 19) % 1270;
            let y = 15 + (i * i * 137 + 23) % 257;
            let r = (ticks / 2 + i as usize * 3) % 20;
            if r < 4 && (x < 770 || x > 1190) {
                self.gem(
                    x,
                    y,
                    if r == 2 { 3 } else { 1 },
                    if r == 2 { PAPER } else { FAINT },
                );
            }
        }
        for i in 0..28usize {
            let t = ticks + i * 29;
            let x = 512 + ((t as f32 * 0.22).sin() * 15.) as i32 + ((197 * i) % 765) as i32;
            let y = 794 - ((i * 39 + 3 * t) % 320) as i32;
            if y < 760 && y > 500 {
                self.gem(x, y, 3, 0x986349);
                self.gem(x, y, 1, GOLD);
            }
        }
    }
    fn title(&mut self, g: &Game) {
        self.rect([121, 112, 89, 1], TRIM);
        self.rect([387, 112, 89, 1], TRIM);
        self.gem(121, 112, 3, GOLD);
        self.gem(476, 112, 3, GOLD);
        self.center(298, 102, 17, GOLD, "D U S K B E L L");
        for (j, c) in g.tower.book.title.chars().enumerate() {
            let size = (405 / g.tower.book.title.chars().count().max(1) as i32).min(130);
            let x = 296 - (size + 6) * (g.tower.book.title.chars().count() as i32) / 2
                + j as i32 * (size + 6);
            let s = c.to_string();
            self.label(x + 4, 155 + (130 - size) / 2, size, 0x100f24, 2, &s);
            self.label(x, 150 + (130 - size) / 2, size, TRIM, 2, &s);
            self.label(x, 147 + (130 - size) / 2, size, PAPER, 2, &s);
        }
        self.center(296, 302, 17, 0xffc990, &g.tower.book.subtitle);
        let choices = g.options();
        for (i, s) in choices.iter().enumerate() {
            let y = 351 + i as i32 * 49;
            let b = [130, y, 332, 46];
            let sel = i == g.cursor;
            if sel {
                self.shade(b, 0x16172a, 175);
                self.rect([135, y, 322, 1], TRIM);
                self.rect([135, y + 45, 322, 1], TRIM);
                for x in [151, 440] {
                    self.gem(x, y + 23, 5, GOLD);
                    self.gem(x, y + 23, 2, TRIM)
                }
            }
            self.center(
                296,
                y + 11,
                21,
                if sel {
                    GOLD
                } else if i == 1 && !g.saves.exists(false) {
                    FAINT
                } else {
                    PAPER
                },
                s,
            );
            self.action(b, (i + 1).to_string());
        }
        self.center(
            296,
            718,
            14,
            FAINT,
            "方向键选择   /   回车确认   /   鼠标点击",
        );
        self.right(1243, 756, 13, FAINT, "MOTA    ◆    02");
    }
    fn overlay(&mut self, g: &Game) {
        match g.page {
            Title => self.title(g),
            Towers | Replays => self.library_panel(g),
            Confirm => {
                self.modal([373, 242, 534, 316], "重新启程？");
                self.center(640, 347, 17, PAPER, "将替换自动续玩进度，手动存档保留。");
                self.choices(g, 413, 405, 454, 61);
            }
            Pause => {
                self.modal([412, 100, 456, 600], "旅途小憩");
                self.choices(g, 451, 202, 378, 56);
            }
            Guide => {
                self.modal([257, 82, 766, 636], "执灯人的小册子");
                let rows = [
                    ("走动", "WASD 或方向键。点击目标只经过空地，亮点是路线。"),
                    ("战斗", "碰撞即决胜。损血标在怪物下方，× 表示打不过。"),
                    ("配装", "宝石与剑盾自动生效，先提升防御或跨过攻击临界点。"),
                    ("寻路", "走上楼梯换层，空格可原路返回。G 飞往已到过的楼层。"),
                    ("机关", "撞击拉杆开启异层银闸。裂墙消耗一把镐，地刺会伤人。"),
                    ("背包", "E 面包，X 怪物手册，V 临界，L 损血，M 静音。"),
                    (
                        "回退",
                        "U 撤回 / Y 重做。T 时间机器，P 导出。F5 存档，F9 读取。",
                    ),
                    ("操作", "回车或 C 确认，数字选项，右键或 Esc 返回。"),
                ];
                for (i, (k, v)) in rows.iter().enumerate() {
                    let y = 192 + i as i32 * 52;
                    self.bold(302, y, 18, GOLD, k);
                    self.text(388, y, 17, PAPER, v);
                }
                self.button([526, 637, 228, 46], "知道了", "Esc", "back", true);
            }
            Book => self.handbook(g),
            Shop => {
                self.modal([372, 126, 536, 548], "商猫的行囊");
                self.actor(3, 411, 219, 64);
                self.text(498, 228, 17, PAPER, "攻击、防御共用涨价计数。");
                self.bold(498, 258, 18, GOLD, &format!("持有   {} G", g.run.hero.gold));
                self.choices(g, 413, 304, 454, 55);
                self.button([531, 600, 218, 42], "离开", "Esc", "back", false);
            }
            Fly => {
                self.modal([351, 143, 578, 514], "楼层跳跃");
                let start = g.cursor / 12 * 12;
                for (i, s) in g.options().iter().enumerate().skip(start).take(12) {
                    let j = (i - start) as i32;
                    self.button(
                        [383 + (j % 2) * 265, 244 + j / 2 * 55, 249, 46],
                        s,
                        "",
                        &(i + 1).to_string(),
                        g.cursor == i,
                    );
                }
                self.button([535, 592, 210, 40], "返回", "Esc", "back", false);
            }
            Talk => {
                let final_talk = g.run.grid()[g.talk_at] == 'P';
                self.modal(
                    [275, 230, 730, 340],
                    if final_talk {
                        &g.tower.book.finale.scene
                    } else {
                        "Lumi   /   塔里的魔女"
                    },
                );
                self.actor(if final_talk { 2 } else { 1 }, 310, 339, 96);
                self.wrap(438, 336, 525, 19, PAPER, &g.room().talk);
                let opts = g.options();
                let count = opts.len() as i32;
                for (i, s) in opts.iter().enumerate() {
                    let w = 652 / count;
                    self.button(
                        [319 + w * i as i32, 474, w - 10, 51],
                        s,
                        &(i + 1).to_string(),
                        &(i + 1).to_string(),
                        g.cursor == i,
                    );
                }
            }
            End => {
                let (name, story) = g.end_text();
                self.shade([0, 0, 690, H], 0x0e1023, 165);
                self.bold(78, 90, 17, GOLD, "终  章     /     D U S K B E L L");
                self.label(74, 142, 44, PAPER, 2, name);
                self.wrap(80, 229, 536, 20, PAPER, story);
                self.text(
                    80,
                    488,
                    17,
                    MINT,
                    &format!(
                        "{}  {} / {}      ·      {} 步      ·      {} 场战斗",
                        g.tower.book.finale.relic,
                        g.run.hero.bell,
                        g.tower.bells(),
                        g.run.steps,
                        g.run.fights
                    ),
                );
                self.choices(g, 80, 568, 493, 65);
                if g.tower.hooks.history && g.time.player.is_none() {
                    self.button([80, 706, 235, 43], "回看旅程", "T", "time", false);
                    self.button([333, 706, 240, 43], "导出回放", "P", "record", false);
                }
                for (i, id) in [1, 0, 2].into_iter().enumerate() {
                    self.actor(id, 756 + i as i32 * 108, 649, 96);
                }
            }
            _ => {}
        }
    }
    pub fn paint(&mut self, g: &Game, tick: usize) {
        self.frame = (tick / 3) % 2;
        self.hits.clear();
        if matches!(g.page, Title | Confirm | End | Towers | Replays)
            || (g.page == Guide && g.return_to == Title)
        {
            self.twilight(tick);
        } else {
            for y in 0..H {
                self.rect(
                    [0, y, W, 1],
                    blend(0x1a1d33, 0x0d0e20, y as u32 * 255 / H as u32),
                );
            }

            if g.page == View {
                self.viewer(g)
            } else {
                self.board(g, false);
                self.play_hud(g)
            }
        }
        self.overlay(g);
        if g.time.player.is_some() {
            self.playback(g);
            return;
        }
        if !g.notice.is_empty() {
            self.rect([250, 764, 780, 32], INK);
            self.center(640, 770, 17, GOLD, &g.notice);
        }
    }
}
