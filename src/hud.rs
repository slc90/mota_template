use crate::{
    art::*,
    board::{cell, compact, info, step_cost},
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
    fn hero_stats(&mut self, g: &Game) {
        let h = &g.run.hero;
        self.panel([22, 176, 226, 313]);
        self.actor(0, 35, 186, 54);
        self.bold(100, 190, 20, PAPER, "执灯人");
        let mut status = Vec::new();
        if h.poison > 0 {
            status.push(format!("毒{}", compact(h.poison)));
        }
        if h.weak > 0 {
            status.push(format!("弱{}", compact(h.weak)));
        }
        if h.curse > 0 {
            status.push("咒".to_string());
        }
        if status.is_empty() {
            self.text(101, 218, 14, MINT, "状态良好");
        } else {
            self.hud_line(100, 218, 134, 14, ROSE, &status.join("  "));
        }
        self.rect([39, 250, 191, 1], LINE);
        let effective = |n: i32| n.saturating_sub(h.weak.max(0)).max(0);
        for (k, (id, name, value, color)) in [
            (17, "生命", h.hp, ROSE),
            (21, "攻击", effective(h.atk), GOLD),
            (22, "防御", effective(h.def), BLUE),
            (32, "魔攻", h.matk, 0xe1acff),
            (33, "魔防", h.mdef, MINT),
            (30, "金币", h.gold, GOLD),
        ]
        .into_iter()
        .enumerate()
        {
            let y = 260 + k as i32 * 36;
            self.icon(id, 38, y, 28);
            self.text(74, y + 5, 16, FAINT, name);
            if h.weak > 0 && matches!(id, 21 | 22) {
                self.gem(114, y + 14, 3, ROSE);
            }
            let text = value.to_string();
            let size = if self.width(&text, 22, 1) > 108 {
                16
            } else {
                22
            };
            self.right(229, y + (28 - size) / 2, size, color, &text);
        }
        self.panel([22, 502, 226, 259]);
        self.band(39, 517, "钥匙");
        for (k, color) in [GOLD, BLUE, ROSE].into_iter().enumerate() {
            let x = 36 + k as i32 * 67;
            self.icon(14 + k, x, 545, 28);
            let text = compact(h.keys[k]);
            self.bold(
                x + 30,
                549,
                if text.len() > 2 { 13 } else { 19 },
                color,
                &text,
            );
        }
        self.band(39, 588, "行囊");
        for (k, (id, v)) in [(21, h.sword), (22, h.shield), (28, h.pick), (29, h.bread)]
            .into_iter()
            .enumerate()
        {
            let x = 39 + (k as i32 % 2) * 101;
            let y = 615 + (k as i32 / 2) * 38;
            self.icon(id, x, y, 31);
            self.text(x + 35, y + 6, 16, PAPER, &format!("× {}", compact(v)));
        }
        self.button([39, 704, 192, 40], "吃面包  +160", "E", "eat", false);
    }

    // Keep custom names, combined traits and extreme numbers inside their cards.
    fn hud_line(&mut self, x: i32, y: i32, w: i32, size: i32, tint: u32, s: &str) {
        let mut font = size;
        while font > 13 && self.width(s, font, 1) > w {
            font -= 1;
        }
        if self.width(s, font, 1) <= w {
            self.bold(x, y, font, tint, s);
            return;
        }
        let mut text = String::new();
        for c in s.chars() {
            text.push(c);
            if self.width(&text, font, 1) > w - font {
                text.pop();
                text.push('…');
                break;
            }
        }
        self.bold(x, y, font, tint, &text);
    }

    fn enemy_card(&mut self, g: &Game, i: usize, arrival: Option<&crate::run::Run>) {
        let e = &g.tower.book.enemies[&g.run.grid()[i]];
        if g.tower.hooks.analyze.is_none() {
            self.text(1040, 307, 16, FAINT, "战斗插件未启用");
            return;
        }
        let r = arrival.unwrap_or(&g.run);
        let b = g.tower.fight(r, i);
        let travel = g.run.hero.hp.saturating_sub(r.hero.hp);
        let blocked = r.hero.hp <= 0;
        self.hud_line(1091, 273, 145, 14, FAINT, &e.6);
        self.hud_line(
            1040,
            306,
            202,
            15,
            PAPER,
            &format!("命 {}    攻 {}    防 {}", e.2, e.3, e.4),
        );
        let extras = if b.support.is_empty() {
            String::new()
        } else {
            format!("   援军 {}", b.support.len())
        };
        let context = if blocked {
            "沿途损血致命".to_string()
        } else if arrival.is_none() {
            format!("暂不可达{extras}")
        } else if travel > 0 {
            format!("沿途 −{travel}{extras}")
        } else if b.loss.is_some() {
            format!("{} 回合   +{} G{extras}", b.rounds, b.gold)
        } else {
            format!("需要突破敌防{extras}")
        };
        self.hud_line(
            1040,
            332,
            200,
            15,
            if travel > 0 { ROSE } else { FAINT },
            &context,
        );
        self.rect([1039, 356, 202, 1], LINE);
        if blocked {
            self.bold(1040, 370, 18, ROSE, "无法抵达战场");
            self.text(1040, 406, 15, FAINT, "尝试绕开红色危险格。");
        } else if let Some(loss) = b.loss {
            let verdict = if b.safe {
                format!("战损 {loss}    余 {}", r.hero.hp.saturating_sub(loss))
            } else {
                format!("战损 {loss}    致命")
            };
            self.hud_line(
                1040,
                368,
                202,
                18,
                if !b.safe {
                    ROSE
                } else if loss == 0 {
                    MINT
                } else {
                    GOLD
                },
                &verdict,
            );
            let gain = match (b.critical, b.saving) {
                (Some(a), Some(s)) => format!("临界 +{a}    减伤 {s}"),
                _ => "无下一临界".into(),
            };
            self.hud_line(1040, 400, 202, 15, BLUE, &gain);
            if let Some(v) = b.benefit {
                self.hud_line(
                    1040,
                    426,
                    202,
                    15,
                    if v < 0 { ROSE } else { MINT },
                    &format!("防御 +1    减伤 {v}"),
                );
            }
        } else {
            self.hud_line(
                1040,
                368,
                202,
                18,
                ROSE,
                &format!("未破防   攻击 +{}", b.need),
            );
            self.text(1040, 404, 15, FAINT, "魔攻也可穿透敌人防御。");
        }
    }

    fn inspection(&mut self, g: &Game) {
        self.panel([1022, 232, 236, 229]);
        let r = &g.run;
        let Some(i) = cell(self.pointer)
            .filter(|&i| r.grid()[i] != '.' || (i != r.pos && step_cost(g, r, i) > 0))
        else {
            self.band(1040, 250, "塔中札记");
            let mut y = 285;
            for (k, s) in r.events.iter().take(2).enumerate() {
                if y > 363 {
                    break;
                }
                y = self.wrap(
                    1040,
                    y,
                    201,
                    15,
                    if k == 0 { PAPER } else { FAINT },
                    &clip_lines(s, if k == 0 { 36 } else { 24 }),
                ) + 5;
            }
            self.rect([1040, 407, 200, 1], LINE);
            self.text(1040, 422, 14, BLUE, "蓝 + 临界");
            self.text(1140, 422, 14, ROSE, "红 + 破防差");
            return;
        };
        let c = r.grid()[i];
        let (name, desc) = info(g, r.floor, c, false);
        if c == '.' {
            self.gem(1060, 270, 10, ROSE);
            self.gem(1060, 270, 5, INK);
        } else {
            self.sample(g, r.floor, c, i, 1039, 247, 42);
        }
        self.hud_line(1091, 248, 145, 18, GOLD, &name);
        let arrival = preview_arrival(g, i);
        if g.tower.book.enemies.contains_key(&c) {
            self.enemy_card(g, i, arrival.as_ref());
            return;
        }
        self.text(1091, 274, 14, FAINT, &coord(i));
        let harm = if "#XMWP".contains(c) {
            0
        } else {
            step_cost(g, r, i)
        };
        if c == '.' {
            let reason = if harm > r.hero.poison.max(0) {
                let field = crate::data::adjacent(i).any(|j| {
                    g.tower
                        .book
                        .enemies
                        .get(&r.grid()[j])
                        .is_some_and(|e| e.6.contains("领域"))
                });
                let (x, y) = crate::data::xy(i);
                let n = crate::data::N;
                let flank = [(x, 1), (y, n)].into_iter().any(|(axis, d)| {
                    axis > 0
                        && axis + 1 < n
                        && r.grid()[i - d] == r.grid()[i + d]
                        && g.tower
                            .book
                            .enemies
                            .get(&r.grid()[i - d])
                            .is_some_and(|e| e.6.contains("夹击"))
                });
                match (field, flank) {
                    (true, true) => "领域 + 夹击",
                    (false, true) => "夹击 · 生命减半",
                    (true, false) => "领域 · 邻格受损",
                    _ => "危险地形",
                }
            } else {
                "中毒"
            };
            self.bold(1040, 307, 16, ROSE, reason);
            self.text(1040, 334, 15, PAPER, "红色路径点会消耗生命。");
        } else {
            self.wrap(1040, 304, 201, 15, PAPER, &clip_lines(&desc, 39));
        }
        if harm > 0 {
            self.hud_line(1040, 393, 200, 15, ROSE, &format!("此格步损   {harm}"));
        }
        if let Some(copy) = arrival {
            let travel = r.hero.hp.saturating_sub(copy.hero.hp);
            if travel > 0 {
                self.hud_line(
                    1040,
                    424,
                    200,
                    15,
                    ROSE,
                    &if copy.hero.hp <= 0 {
                        "沿途损血致命".to_string()
                    } else {
                        format!("路径合计   −{travel}")
                    },
                );
            }
        }
    }

    pub fn play_hud(&mut self, g: &Game) {
        let h = &g.run.hero;
        self.floor_info(g, g.run.floor);
        self.hero_stats(g);
        self.panel([1022, 38, 236, 180]);
        self.band(1040, 57, &g.tower.book.finale.relic);
        let bells = g.tower.bells();
        self.right(1240, 88, 18, GOLD, &format!("{} / {}", h.bell, bells));
        for id in 0..bells.min(3) {
            let x = 1038 + id * 42;
            self.icon(23, x, 80, 38);
            if h.bell <= id {
                self.shade([x, 80, 38, 38], PANEL, 185);
            }
        }
        self.wrap(1040, 129, 201, 15, PAPER, &clip_lines(&g.room().hint, 39));
        self.inspection(g);
        if g.time.player.is_some() {
            return;
        }
        self.panel([1022, 475, 236, 286]);
        self.band(1040, 492, "旅途");
        for (k, (name, key, act)) in [
            ("怪物手册", "X", "book"),
            ("楼层飞行", "G", "fly"),
            ("时间", "T", "time"),
            ("撤回一步", "U", "undo"),
            (
                if g.details {
                    "临界 · 开"
                } else {
                    "临界 · 关"
                },
                "V",
                "details",
            ),
            ("菜单", "Esc", "back"),
        ]
        .into_iter()
        .enumerate()
        {
            self.button([1039, 523 + k as i32 * 38, 202, 33], name, key, act, false);
        }
        self.center(640,773,14,FAINT,"方向键 / WASD  移动     ·     点击寻路     ·     空格  脚下楼梯     ·     L  战损     ·     V  临界     ·     M  声音");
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

// Forecast the hovered route on a disposable snapshot. Flanking and draining
// depend on remaining HP, so costs cannot simply be added from map labels.
fn preview_arrival(g: &Game, i: usize) -> Option<crate::run::Run> {
    let path = g.run.route(i)?;
    let mut r = g.run.clone();
    for j in path.into_iter().skip(1) {
        if "MWP".contains(r.grid()[j]) {
            break;
        }
        r.pos = j;
        r.steps = r.steps.saturating_add(1);
        let loss = g.tower.harm(&r, j);
        r.hero.hp = r.hero.hp.saturating_sub(loss);
        if r.hero.hp <= 0 {
            break;
        }
        g.tower.trigger(&mut r, &coord(j), "step");
        let loss = if r.grid()[j] == '^' {
            30 * (g.tower.floors[r.floor].zone as i32 + 1)
        } else {
            0
        };
        r.hero.hp = r.hero.hp.saturating_sub(loss);
        if r.hero.hp <= 0 {
            break;
        }
    }
    Some(r)
}

fn clip_lines(s: &str, cap: usize) -> String {
    let line = s.replace(['\r', '\n'], " ");
    if line.chars().count() <= cap {
        line
    } else {
        format!("{}…", line.chars().take(cap - 1).collect::<String>())
    }
}
