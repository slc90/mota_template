use crate::{
    art::*,
    data::{N, index, xy},
    game::Game,
    run::coord,
};

fn atlas(g: &Game, c: char, i: usize, level: usize) -> Option<(bool, usize)> {
    if let Some(e) = g.tower.book.enemies.get(&c) {
        return Some((true, e.1));
    }
    if let Some(t) = g.tower.book.items.get(&c) {
        return Some((false, t.1));
    }
    let col = match c {
        '@' => return Some((true, 0)),
        'W' => return Some((true, 1)),
        'P' => return Some((true, 2)),
        'M' => return Some((true, 3)),
        '#' => match (i * 37 + i * i * 5 + level * 29) % 31 {
            1 | 4 | 7 | 9 | 12 | 19 => 5,
            3 | 10 | 13 | 28 => 6,
            2 | 6 | 20 | 21 => 7,
            _ => 4,
        },
        'Y' => 8,
        'B' => 9,
        'R' => 10,
        'X' => 11,
        '>' => 12,
        '<' => 13,
        'x' => 24,
        '^' => 25,
        '/' => 26,
        '~' => 27,
        _ => return None,
    };
    Some((false, col))
}
pub fn board_position(i: usize) -> (i32, i32) {
    let (x, y) = xy(i);
    (X + x as i32 * 64, Y + y as i32 * 64)
}
pub fn cell(p: (i32, i32)) -> Option<usize> {
    if !inside([X, Y, 704, 704], p) {
        return None;
    }
    index(((p.0 - X) / 64) as usize, ((p.1 - Y) / 64) as usize)
}
impl Art {
    pub fn sample(&mut self, g: &Game, level: usize, c: char, i: usize, x: i32, y: i32, size: i32) {
        let zone = g.tower.floors[level].zone;
        if let Some((is_cast, col)) = atlas(g, c, i, level) {
            let row = if is_cast {
                self.frame
            } else {
                zone * 2 + self.frame
            };
            self.sprite(is_cast, col, row, x, y, size)
        }
    }
    fn brackets(&mut self, x: i32, y: i32, color: u32) {
        for u in [0, 1] {
            for v in [0, 1] {
                self.rect([x + 1 + u * 48, y + 1 + v * 59, 14, 3], color);
                self.rect([x + 1 + u * 59, y + 1 + v * 48, 3, 14], color);
            }
        }
    }
    pub fn board(&mut self, g: &Game, viewer: bool) {
        let level = if viewer { g.view_floor } else { g.run.floor };
        let preview;
        let grid = if viewer {
            preview = g.draft.grid(&g.tower.floors[level], level);
            &preview[..]
        } else {
            g.run.grid()
        };
        let z = g.tower.floors[level].zone;
        let row = z * 2 + self.frame;
        self.rect([X - 10, Y - 10, 724, 724], 0x090b17);
        self.border([X - 10, Y - 10, 724, 724], TRIM);
        self.border([X - 6, Y - 6, 716, 716], 0x544561);
        for u in [X - 10, X + 713] {
            for v in [Y - 10, Y + 713] {
                self.gem(u, v, 6, TRIM);
                self.gem(u, v, 3, GOLD);
            }
        }
        for k in 0..N {
            self.center(
                X + 32 + 64 * k as i32,
                12,
                13,
                FAINT,
                &((b'A' + k as u8) as char).to_string(),
            );
            self.center(
                X - 20,
                Y + 25 + 64 * k as i32,
                12,
                FAINT,
                &(k + 1).to_string(),
            );
        }
        for (i, &c) in grid.iter().enumerate() {
            let (x, y) = board_position(i);
            self.sprite(false, (i * 17 + i / 5 + level) % 4, row, x, y, 64);
            if c == '#' || c == '/' {
                self.sample(g, level, c, i, x, y, 64);
            } else {
                if i < N || grid[i - N] == '#' {
                    self.shade([x, y, 64, 7], 0x080a16, 95)
                }
                if i % N == 0 || grid[i - 1] == '#' {
                    self.shade([x, y, 5, 64], 0x080a16, 75)
                }
                if c != '.' {
                    let monster = g.tower.book.enemies.get(&c);
                    let actor = monster.is_some() || "WPM@".contains(c);
                    if actor {
                        self.shade([x + 9, y + 47, 46, 10], 0x060719, 170);
                    }
                    let label = monster.is_some() && g.show_loss && !viewer;
                    let pad = if "YBRX><^~".contains(c) {
                        0
                    } else if actor {
                        2
                    } else {
                        6
                    };
                    if label {
                        self.sample(g, level, c, i, x + 6, y, 52)
                    } else {
                        self.sample(g, level, c, i, x + pad, y + pad, 64 - 2 * pad)
                    }
                    if let Some(e) = monster.filter(|_| label) {
                        let (loss, color) = match e.forecast(&g.run.hero) {
                            Some(b) if b.safe => (
                                b.loss.to_string(),
                                if b.loss == 0 {
                                    MINT
                                } else if b.loss < 100 {
                                    GOLD
                                } else {
                                    ROSE
                                },
                            ),
                            _ => ("×".to_string(), ROSE),
                        };
                        let w = self.width(&loss, 14, 1) + 12;
                        self.rect([x + 32 - w / 2, y + 46, w, 18], 0x0a0c1a);
                        self.center(x + 32, y + 47, 14, color, &loss);
                    }
                }
            }
            self.action([x, y, 64, 64], coord(i));
        }
        if viewer {
            let (x, y) = board_position(g.focus);
            self.brackets(x, y, GOLD);
        } else {
            let (x, y) = board_position(g.run.pos);
            self.shade([x + 1, y + 1, 62, 62], 0xffaf35, 68);
            self.brackets(x, y, GOLD);
            self.shade([x + 9, y + 50, 46, 10], 0x160c15, 170);
            let (a, b) = self.fx.shift(x, y);
            self.actor(0, a, b - 2, 64);
            self.flashes(g);
            if let Some(i) = cell(self.pointer) {
                if let Some(path) = g.run.route(i) {
                    for &k in path.iter().skip(1).take(path.len().saturating_sub(2)) {
                        let (x, y) = board_position(k);
                        self.gem(x + 32, y + 32, 4, MINT);
                    }
                }
            }
        }
        if let Some(i) = cell(self.pointer) {
            let (x, y) = board_position(i);
            self.brackets(x, y, MINT);
        }
    }
}

pub fn info(g: &Game, f: usize, c: char, viewer: bool) -> (String, String) {
    let floor = &g.tower.floors[f];
    if let Some(e) = g.tower.book.enemies.get(&c) {
        return (
            e.0.clone(),
            format!(
                "{}  ·  生命 {}\n攻 {}    防 {}    {} G\n预计损血  {}",
                e.6,
                e.2,
                e.3,
                e.4,
                e.5,
                e.damage(&g.run.hero)
            ),
        );
    }
    if let Some(it) = g.tower.book.items.get(&c) {
        return (
            it.0.clone(),
            match c {
                'h' => "存入背包。按 H 使用，恢复 160 点生命。".into(),
                'i' => "撞上有裂痕的墙时消耗一把，打开暗道。".into(),
                '*' => g.tower.book.finale.hint.clone(),
                _ => format!("拾取后{} +{}", crate::rules::label(&it.2), it.3),
            },
        );
    }
    let (name, details) = match c {
        '#' => ("砖墙", "不可通行。".into()),
        '.' => ("石板路", "点选目标，沿空地前进。".into()),
        '/' => ("裂墙", "携带破墙镐时撞向它。".into()),
        'M' => (
            "商猫",
            "可购买药水、钥匙和永久强化。攻防升级会逐次涨价。".into(),
        ),
        'Y' => ("金门", "消耗一把黄钥匙。".into()),
        'B' => ("海蓝门", "消耗一把蓝钥匙。".into()),
        'R' => ("朱红门", "消耗一把红钥匙。".into()),
        '>' => ("上行阶梯", format!("前往第 {} 层", f + 2)),
        '<' => ("下行阶梯", format!("返回第 {f} 层")),
        'W' | 'P' => (
            if c == 'W' { "魔女 Lumi" } else { "公主" },
            if viewer {
                floor.talk.clone()
            } else {
                "靠近交谈。".into()
            },
        ),
        'X' | 'x' => (
            if c == 'x' { "拉杆" } else { "银闸" },
            format!(
                "「{}」{}",
                floor.link,
                if viewer {
                    format!(
                        "关联：{}",
                        g.tower
                            .floors
                            .iter()
                            .enumerate()
                            .filter(|(_, r)| r.link == floor.link)
                            .map(|(j, _)| format!("{}F", j + 1))
                            .collect::<Vec<_>>()
                            .join(" / ")
                    )
                } else if c == 'x' {
                    "拉下它，远处的银闸就会打开。".into()
                } else {
                    "找到对应的拉杆。".into()
                }
            ),
        ),
        '^' => (
            "地刺",
            format!("每次经过损失 {} 点生命。", 30 * (floor.zone + 1)),
        ),
        '~' => ("镜面法阵", "通往本层另一座法阵。".into()),
        _ => ("起点", "旅程从这里开始。".into()),
    };
    (name.into(), details)
}
