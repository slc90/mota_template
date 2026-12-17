use crate::{art::*, board::info, game::Game, run::coord};
impl Art {
    pub fn viewer(&mut self, g: &Game) {
        let f = g.view_floor;
        let room = &g.tower.floors[f];
        let tile = g.draft.grid(room, f)[g.focus];
        self.floor_info(g, f);
        self.panel([22, 181, 226, 580]);
        self.band(39, 201, "塔楼查看器");
        self.button([39, 239, 87, 39], "上一层", "", "prev", false);
        self.button([142, 239, 87, 39], "下一层", "", "next", false);
        self.text(
            39,
            299,
            15,
            FAINT,
            &format!("floors/{}.json", g.tower.book.floors[f]),
        );
        self.text(
            39,
            327,
            15,
            FAINT,
            &format!("配乐    {}.wav", g.tower.book.themes[room.zone]),
        );
        self.band(39, 374, "初次抵达");
        self.wrap(39, 406, 192, 15, PAPER, &room.intro);
        self.band(39, 497, "守卫事件");
        self.wrap(
            39,
            528,
            192,
            15,
            PAPER,
            if room.after.is_empty() {
                "本层无首领对白"
            } else {
                &room.after
            },
        );
        self.button([39, 643, 192, 40], "重读配置", "R", "reload", false);
        self.button([39, 701, 192, 40], "离开查看器", "Esc", "back", false);
        self.panel([1022, 38, 236, 723]);
        self.band(1040, 60, "格子详情");
        let (name, desc) = info(g, f, tile, true);
        self.sprite(false, 1, room.zone * 2, 1084, 112, 112);
        self.sample(g, f, tile, g.focus, 1084, 112, 112);
        self.center(1140, 245, 22, PAPER, &name);
        self.center(
            1140,
            281,
            16,
            FAINT,
            &format!("{}    /    {}", coord(g.focus), tile),
        );
        let y = self.wrap(1040, 329, 201, 16, PAPER, &desc) + 12;
        if tile == 'W' && !room.gifts.is_empty() {
            self.band(1040, y, "赠礼选项");
            for (j, sym) in room.gifts.iter().enumerate() {
                let it = &g.tower.book.items[sym];
                let top = y + 35 + j as i32 * 40;
                self.icon(it.1, 1040, top, 32);
                self.text(1083, top + 7, 16, GOLD, &it.0);
            }
        } else if tile == 'M' {
            for (j, o) in g.tower.book.shop.iter().enumerate() {
                self.text(
                    1040,
                    y + 29 * j as i32,
                    14,
                    GOLD,
                    &format!("{}    {} G", o.0, o.4),
                );
            }
        } else if tile == 'P' {
            self.wrap(
                1040,
                y,
                201,
                15,
                GOLD,
                &format!(
                    "全部集齐 → {}\n未集齐 → {}",
                    g.tower.book.complete[0], g.tower.book.ending[0]
                ),
            );
        }
        let brush = g
            .draft
            .brush
            .map(|c| c.to_string())
            .unwrap_or_else(|| "无".into());
        self.band(1040, 610, &format!("草稿   /   取样 {brush}"));
        self.button([1040, 650, 94, 39], "取样", "C", "copy", false);
        self.button([1146, 650, 94, 39], "放置", "V", "paste", false);
        self.button([1040, 701, 94, 39], "撤回", "Z", "undo", false);
        self.button([1146, 701, 94, 39], "导出", "E", "export", false);
        if g.notice.is_empty() {
            self.center(640,771,15,FAINT,"←  →   换层      点选格子查看      Del   清空      草稿不覆盖原图和存档      Esc   返回");
        }
    }
}
