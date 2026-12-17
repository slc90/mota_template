use crate::{
    art::*,
    game::{Game, Page},
    history::SPEED,
};
impl Art {
    pub fn library_panel(&mut self, g: &Game) {
        let tower = g.page == Page::Towers;
        self.modal(
            [276, 80, 728, 640],
            if tower {
                "切换塔楼"
            } else {
                "回放收藏"
            },
        );
        let options = g.options();
        let start = g.cursor / 7 * 7;
        self.text(
            319,
            168,
            16,
            FAINT,
            &format!(
                "{}   /   {}   ·   {}",
                g.tower.project.title,
                g.tower.book.title,
                if tower {
                    "每座塔都有独立进度"
                } else {
                    "本塔的记录，观看不会改变进度"
                }
            ),
        );
        if options.is_empty() {
            self.center(
                640,
                365,
                21,
                PAPER,
                "旅程中按 P 导出回放，或将 .mtr 放到本塔的回放目录。",
            );
        }
        for (i, name) in options.iter().enumerate().skip(start).take(7) {
            let y = 208 + (i - start) as i32 * 56;
            self.button(
                [314, y, 652, 47],
                name,
                "",
                &(i + 1).to_string(),
                i == g.cursor,
            );
        }
        self.button([513, 637, 254, 44], "返回标题", "Esc", "back", false);
        if options.len() > 7 {
            self.button([314, 637, 172, 44], "上一页", "", "prev", false);
            self.button([794, 637, 172, 44], "下一页", "", "next", false);
        }
    }
    pub fn playback(&mut self, g: &Game) {
        let p = g.time.player.as_ref().unwrap();
        self.hits.clear();
        if p.confirm {
            self.modal([305, 243, 670, 318], "从这里接管？");
            self.center(
                640,
                350,
                18,
                PAPER,
                "将替换本塔自动进度，保留手动存档与原始回放文件。",
            );
            self.button([363, 437, 252, 54], "取消", "Esc", "back", false);
            self.button([665, 437, 252, 54], "接管", "Enter", "fork", true);
            return;
        }
        let line = &g.time.tape;
        let id = p.route[p.pos];
        let last = p.route.len() - 1;
        let branch = p
            .branches
            .iter()
            .position(|n| Some(n) == p.route.last())
            .unwrap_or(0)
            + 1;
        // Leave the entire 11 x 11 field visible, including the stair landings.
        self.panel([1022, 475, 236, 286]);
        self.bold(
            1038,
            491,
            18,
            GOLD,
            if p.imported {
                "旅程回放"
            } else {
                "时间机器"
            },
        );
        self.right(1242, 493, 15, MINT, &format!("{} / {}", p.pos, last));
        self.text(
            1039,
            521,
            15,
            FAINT,
            &format!(
                "{:02}F   {}   ·   {}",
                g.run.floor + 1,
                crate::run::coord(g.run.pos),
                line.nodes[id].command.chars().take(10).collect::<String>()
            ),
        );
        self.button([1038, 549, 55, 34], "上步", "", "left", false);
        self.button(
            [1098, 549, 84, 34],
            if p.playing {
                "暂停"
            } else if last == p.pos {
                "重播"
            } else {
                "播放"
            },
            "",
            "toggle",
            true,
        );
        self.button([1187, 549, 55, 34], "下步", "", "right", false);
        self.button([1038, 590, 55, 33], "−", "", "down", false);
        self.center(1140, 597, 17, MINT, &format!("{}×", SPEED[p.speed]));
        self.button([1187, 590, 55, 33], "+", "", "up", false);
        self.button(
            [1038, 630, 204, 34],
            &format!("分支 {branch} / {}", p.branches.len()),
            "Tab",
            "tab",
            false,
        );
        self.button([1038, 671, 204, 34], "接着玩", "Enter", "fork", false);
        self.button([1038, 712, 98, 34], "导出", "P", "record", false);
        self.button([1144, 712, 98, 34], "返回", "Esc", "back", false);
        self.rect([0, 764, W, 36], INK);
        self.bold(
            30,
            773,
            15,
            GOLD,
            &line.author.chars().take(8).collect::<String>(),
        );
        self.right(1243, 774, 14, FAINT, "空格 播放   ·   ↑↓ 变速");
        self.rect([166, 780, 885, 4], LINE);
        let x = |n: usize| 166 + (n * 885 / last.max(1)) as i32;
        self.rect([166, 780, x(p.pos) - 166, 4], MINT);
        for (i, &n) in p.route.iter().enumerate().skip(1) {
            if line.nodes[n].frame.run.floor != line.nodes[p.route[i - 1]].frame.run.floor {
                self.gem(x(i), 782, 5, GOLD);
            }
        }
        self.gem(x(p.pos), 782, 8, PAPER);
        self.gem(x(p.pos), 782, 4, MINT);
        if !g.notice.is_empty() {
            self.rect([252, 1, 769, 33], INK);
            self.center(640, 9, 16, GOLD, &g.notice);
        }
    }
}
