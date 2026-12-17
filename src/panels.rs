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
        use crate::{combat, run::coord};
        const ROWS: usize = 8;
        let (t, r) = (&g.tower, &g.run);
        let cells = combat::entries(t, r);
        self.modal([90, 42, 1100, 716], "怪物手册   /   本层战术");
        self.bold(
            127,
            74,
            16,
            FAINT,
            &format!("{:02} F    /    {} 种阵容", r.floor + 1, cells.len()),
        );
        self.button([1030, 61, 126, 40], "返回", "X", "back", false);
        if cells.is_empty() {
            self.gem(640, 341, 9, MINT);
            self.center(640, 387, 22, PAPER, "本层已无敌人");
            return;
        }
        let selection = g.cursor.min(cells.len() - 1);
        let start = selection / ROWS * ROWS;
        let end = cells.len().min(start + ROWS);
        self.rect([540, 142, 1, 585], LINE);
        self.text(128, 137, 15, FAINT, "目标   /   代表格");
        self.right(501, 137, 15, FAINT, "预计损血");
        for (n, &i) in cells.iter().enumerate().take(end).skip(start) {
            let e = &t.book.enemies[&r.grid()[i]];
            let b = t.fight(r, i);
            let y = 165 + (n - start) as i32 * 62;
            let area = [122, y, 397, 56];
            let selected = n == selection;
            let hot = inside(area, self.pointer);
            self.rect(
                area,
                if selected {
                    0x3c3040
                } else if hot {
                    0x303656
                } else {
                    0x20243f
                },
            );
            if selected || hot {
                self.border(area, if selected { GOLD } else { LINE });
            }
            if selected {
                self.rect([122, y, 3, 56], GOLD);
            }
            self.action(area, format!("册{}", n + 1));
            self.center(
                146,
                y + 19,
                14,
                if selected { GOLD } else { FAINT },
                &(n + 1).to_string(),
            );
            self.actor(e.1, 164, y + 5, 46);
            self.bold(221, y + 7, 17, PAPER, &short(&e.0, 9));
            let note = if b.support.is_empty() {
                short(&e.6, 10)
            } else {
                format!("援军 × {}", b.support.len())
            };
            self.text(221, y + 31, 14, FAINT, &format!("{}   {note}", coord(i)));
            let color = if !b.safe {
                ROSE
            } else if b.loss == Some(0) {
                MINT
            } else {
                GOLD
            };
            let value = b
                .loss
                .map_or_else(|| "未破防".to_string(), |v| v.to_string());
            self.right(502, y + 17, 18, color, &value);
        }
        if start > 0 {
            self.button(
                [122, 682, 110, 39],
                "上一页",
                "",
                &format!("册{}", start - ROWS + 1),
                false,
            );
        }
        if end < cells.len() {
            self.button(
                [409, 682, 110, 39],
                "下一页",
                "",
                &format!("册{}", end + 1),
                false,
            );
        }
        self.center(
            320,
            692,
            16,
            FAINT,
            &format!("{}  /  {} 页", start / ROWS + 1, cells.len().div_ceil(ROWS)),
        );
        let i = cells[selection];
        let e = &t.book.enemies[&r.grid()[i]];
        let b = t.fight(r, i);
        self.actor(e.1, 559, 137, 82);
        self.bold(651, 146, 24, PAPER, &short(&e.0, 11));
        let allies = b
            .support
            .iter()
            .copied()
            .map(coord)
            .collect::<Vec<_>>()
            .join("、");
        let context = if allies.is_empty() {
            "单独迎战".into()
        } else {
            format!("支援  {allies}")
        };
        self.text(
            652,
            186,
            16,
            FAINT,
            &format!("{}   /   {context}", coord(i)),
        );
        let (verdict, tint) = match b.loss {
            None => ("未破防".into(), ROSE),
            Some(v) if b.lethal => (format!("致命  −{v}"), ROSE),
            Some(0) => ("无伤".into(), MINT),
            Some(v) => (format!("损血  {v}"), GOLD),
        };
        self.right(1150, 150, 22, tint, &verdict);
        if let Some(loss) = b.loss {
            let hp = r.hero.hp.saturating_sub(loss).max(0);
            self.right(1150, 186, 15, FAINT, &format!("战后生命  {hp}"));
        }
        self.rect([563, 227, 593, 69], INK);
        for (x, k, v) in [
            (637, "生命", e.2),
            (785, "攻击", e.3),
            (933, "防御", e.4),
            (1081, "基础金币", e.5),
        ] {
            self.center(x, 236, 15, FAINT, k);
            self.center(x, 260, 19, PAPER, &v.to_string());
        }
        self.bold(568, 315, 17, BLUE, "战斗推演");
        if b.loss.is_some() {
            self.right(
                1151,
                316,
                15,
                FAINT,
                &format!(
                    "主敌  每刀 {}  /  敌攻 {}     共 {} 回合     金币 +{}",
                    b.hit, b.counter, b.rounds, b.gold
                ),
            );
        } else {
            self.right(1151, 316, 16, ROSE, "有敌人能挡下你的全部伤害");
        }
        let display = |v: Option<i32>| v.map_or_else(|| "—".to_string(), |k| k.to_string());
        for (x, title, val) in [
            (660, "临界加攻", b.critical),
            (859, "临界减伤", b.saving),
            (1058, "防御 +1 收益", b.benefit),
        ] {
            self.rect([x - 96, 352, 192, 70], 0x232842);
            self.center(x, 360, 15, FAINT, title);
            let color = match val {
                None => FAINT,
                Some(n) if n < 0 => ROSE,
                Some(_) => MINT,
            };
            self.center(x, 384, 21, color, &display(val));
        }
        if b.need > 0 {
            self.center(
                860,
                437,
                16,
                GOLD,
                &format!("破防缺口  攻击 +{}    /    魔攻可穿透防御", b.need),
            );
        } else {
            self.center(
                860,
                437,
                15,
                FAINT,
                "临界指少打至少一回合；减伤为负时，强化反而更危险。",
            );
        }
        self.rect([563, 473, 593, 1], LINE);
        self.bold(568, 490, 17, GOLD, "特性说明");
        self.right(1151, 491, 14, FAINT, "按当前属性推演，不含沿途步损");
        for (n, skill) in combat::explain(e).iter().enumerate() {
            let x = 572 + (n % 2) as i32 * 296;
            let y = 528 + (n / 2) as i32 * 25;
            self.gem(x, y + 9, 3, TRIM);
            self.text(x + 11, y, 16, PAPER, skill);
        }
    }
}

fn short(s: &str, limit: usize) -> String {
    if s.chars().count() <= limit {
        s.to_owned()
    } else {
        format!("{}…", s.chars().take(limit - 1).collect::<String>())
    }
}
