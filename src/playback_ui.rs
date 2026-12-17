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
        self.rect([0, 665, W, 135], 0x101326);
        self.rect([0, 665, W, 1], TRIM);
        self.bold(
            36,
            678,
            17,
            GOLD,
            if p.imported {
                "旅程回放"
            } else {
                "时间机器"
            },
        );
        self.text(
            141,
            679,
            16,
            MINT,
            &format!(
                "{}  ·  {} / {}   ·   {:02}F   {}   /   {}",
                line.author.chars().take(12).collect::<String>(),
                p.pos,
                last,
                g.run.floor + 1,
                crate::run::coord(g.run.pos),
                line.nodes[id].command.chars().take(12).collect::<String>()
            ),
        );
        self.right(
            1242,
            679,
            16,
            FAINT,
            if g.notice.is_empty() {
                "拖动时间轴   /   空格 播放   /   ↑↓ 变速   /   Tab 切换分支"
            } else {
                &g.notice
            },
        );
        self.rect([42, 713, 1196, 4], 0x3c3e57);
        let x = |n: usize| 42 + (n * 1196 / last.max(1)) as i32;
        self.rect([42, 713, x(p.pos) - 42, 4], MINT);
        for (i, &n) in p.route.iter().enumerate().skip(1) {
            if line.nodes[n].frame.run.floor != line.nodes[p.route[i - 1]].frame.run.floor {
                self.gem(x(i), 715, 5, GOLD);
            }
        }
        self.gem(x(p.pos), 715, 8, PAPER);
        self.gem(x(p.pos), 715, 4, MINT);
        for (x, w, title, key, cmd) in [
            (32, 88, "起点", "", "home"),
            (126, 92, "上步", "←", "left"),
            (
                224,
                102,
                if p.playing {
                    "暂停"
                } else if last == p.pos {
                    "重播"
                } else {
                    "播放"
                },
                "",
                "toggle",
            ),
            (332, 92, "下步", "→", "right"),
            (430, 64, "−", "", "down"),
            (577, 64, "+", "", "up"),
            (
                647,
                166,
                &format!("分支 {branch}/{}", p.branches.len()),
                "",
                "tab",
            ),
            (819, 101, "导出", "P", "record"),
            (926, 171, "接着玩", "Enter", "fork"),
            (1103, 145, "返回", "Esc", "back"),
        ] {
            self.button([x, 736, w, 44], title, key, cmd, cmd == "toggle");
        }
        self.center(536, 749, 17, MINT, &format!("{}×", SPEED[p.speed]));
    }
}
