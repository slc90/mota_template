//! The index and reverse links are derived from the selected tower, not a saved game.
use super::*;
use crate::rules::label;

pub(super) struct Entry<'a> {
    pub id: String,
    name: &'a str,
    pub kind: &'a str,
    index: usize,
    symbol: Option<char>,
}
impl<'a> Entry<'a> {
    fn new(
        id: impl ToString,
        name: &'a str,
        kind: &'a str,
        index: usize,
        symbol: Option<char>,
    ) -> Self {
        Self {
            id: id.to_string(),
            name,
            kind,
            index,
            symbol,
        }
    }
}
pub(super) fn entries(g: &Game, tab: Tab) -> Vec<Entry<'_>> {
    let b = &g.tower.book;
    let db = &g.tower.project.db;
    let mut rows: Vec<_> = match tab {
        Map => Vec::new(),
        Actor => db
            .actors
            .iter()
            .map(|(id, x)| Entry::new(id, &x.name, "cast", x.index, Some(x.symbol)))
            .collect(),
        Monster => b
            .enemies
            .iter()
            .map(|(&c, x)| Entry::new(c, &x.0, "cast", x.1, Some(c)))
            .collect(),
        Item => b
            .items
            .iter()
            .map(|(&c, x)| Entry::new(c, &x.0, "tile", x.1, Some(c)))
            .collect(),
        Gear => db
            .equipment
            .iter()
            .map(|(id, x)| Entry::new(id, &x.name, "tile", b.items[&x.item].1, Some(x.item)))
            .collect(),
        Status => db
            .statuses
            .iter()
            .map(|(id, x)| Entry::new(id, &x.name, "状态", 0, None))
            .collect(),
        Shop => db
            .shops
            .keys()
            .map(|id| Entry::new(id, id, "cast", 3, (id == &b.shop_id).then_some('M')))
            .collect(),
        Event => db
            .events
            .iter()
            .map(|(id, x)| Entry::new(id, &x.name, "事件", 0, None))
            .collect(),
        Atlas | Audio => db
            .assets
            .iter()
            .filter(|(_, x)| matches!(x.kind.as_str(), "bgm" | "se") == (tab == Audio))
            .map(|(id, x)| Entry::new(id, &x.name, &x.kind, x.index, None))
            .collect(),
    };
    rows.sort_by_key(|x| {
        (
            match x.kind {
                "tile" | "bgm" => 0,
                "cast" | "se" => 1,
                _ => 2,
            },
            x.index,
        )
    });
    rows
}

pub(super) fn cue(g: &mut Game, id: &str) -> Result<(), String> {
    if g.muted || !g.audio_enabled {
        return Err("当前已静音，无法预听".into());
    }
    g.extra_cue = id.to_string();
    Ok(())
}

pub(super) fn locations(g: &Game, x: &Entry<'_>) -> Vec<(usize, usize, String)> {
    let mut links = Vec::new();
    let t = &g.tower;
    let tab = g.browser.tab;
    let trait_name = match x.id.as_str() {
        "poison" => "毒",
        "weak" => "衰弱",
        "curse" => "诅咒",
        _ => "",
    };
    for (f, r) in t.floors.iter().enumerate() {
        if tab == Event || x.kind == "se" {
            for (pos, id) in &r.events {
                let hit = if tab == Event {
                    id == &x.id
                } else {
                    t.project.db.events.get(id).is_some_and(|ev| ev.cue == x.id)
                };
                if hit {
                    links.push((
                        f,
                        square(pos).unwrap_or_else(|| r.landing()),
                        if pos == "enter" {
                            "入层".into()
                        } else {
                            pos.clone()
                        },
                    ))
                }
            }
        } else if x.kind == "bgm" {
            if theme(g, f) == x.id {
                links.push((f, r.landing(), "配乐".into()))
            }
        } else {
            for (i, c) in g.draft.grid(r, f).into_iter().enumerate() {
                let hit = match tab {
                    Atlas => {
                        crate::board::atlas(g, c, i, f) == Some((x.kind == "cast", x.index))
                            && x.kind != "background"
                            || (x.kind == "tile"
                                && (i * 17 + i / 5 + f) % 4 == x.index
                                && c != '#'
                                && c != '/')
                    }
                    Status => t.book.enemies.get(&c).is_some_and(|e| {
                        e.6.split('+')
                            .any(|s| s.split(':').next() == Some(trait_name))
                    }),
                    _ => x.symbol == Some(c),
                };
                if hit {
                    links.push((f, i, coord(i)))
                }
                if matches!(tab, Item | Gear)
                    && c == 'W'
                    && x.symbol.is_some_and(|k| r.gifts.contains(&k))
                {
                    links.push((f, i, format!("赠 {}", coord(i))))
                }
            }
        }
    }
    links
}

struct Card {
    fields: Vec<(&'static str, String)>,
    text: String,
}
fn card(g: &Game, x: &Entry<'_>) -> Card {
    let db = &g.tower.project.db;
    let b = &g.tower.book;
    let id = &x.id;
    let mut fields = Vec::new();
    let mut text = String::new();
    match g.browser.tab {
        Actor => {
            let a = &db.actors[id];
            text = a.desc.clone();
            if a.symbol == '@' {
                let h = &b.start;
                fields = vec![
                    ("初始生命", h.hp.to_string()),
                    ("攻击", h.atk.to_string()),
                    ("防御", h.def.to_string()),
                    ("魔攻", h.matk.to_string()),
                    ("魔防", h.mdef.to_string()),
                    ("金币", h.gold.to_string()),
                ];
                text.push_str(&format!("\n\n钥匙   黄 {}    蓝 {}    红 {}\n背包   破墙镐 {}    面包 {}    信物 {}\n状态   中毒 {}    衰弱 {}    诅咒 {}",h.keys[0],h.keys[1],h.keys[2],h.pick,h.bread,h.bell,h.poison,h.weak,h.curse));
            } else {
                fields = vec![
                    ("地图符号", a.symbol.to_string()),
                    ("角色列", a.index.to_string()),
                ]
            }
        }
        Monster => {
            let e = &b.enemies[&x.symbol.unwrap()];
            fields = vec![
                ("生命", e.2.to_string()),
                ("攻击", e.3.to_string()),
                ("防御", e.4.to_string()),
                ("金币", e.5.to_string()),
                ("特性", e.6.clone()),
                ("角色列", e.1.to_string()),
            ];
            text = crate::combat::explain(e).join("\n");
            let h = &g.run.hero;
            text.push_str(&format!("\n\n试算基准    生命 {}    攻击 {}    防御 {}    魔攻 {}    魔防 {}\n点右侧坐标，在对应楼层查看包含援军的战斗预估。",h.hp,h.atk,h.def,h.matk,h.mdef));
        }
        Item | Gear => {
            let c = x.symbol.unwrap();
            let it = &b.items[&c];
            fields = vec![
                ("地图符号", c.to_string()),
                ("图块列", it.1.to_string()),
                ("效果键", it.2.clone()),
                ("属性", label(&it.2).into()),
                ("增量", it.3.to_string()),
                ("道具名", it.0.clone()),
            ];
            text = if g.browser.tab == Gear {
                db.equipment[id].desc.clone()
            } else {
                info(g, g.view_floor, c, true).1
            };
        }
        Status => {
            text = db.statuses[id].desc.clone();
            text.push_str("\n\n右侧列出带有该特性的敌人所在位置。");
        }
        Event => {
            let ev = &db.events[id];
            fields = vec![
                ("触发方式", ev.when.clone()),
                ("触发次数", if ev.once { "一次" } else { "可重复" }.into()),
                ("音效", ev.cue.clone()),
                ("效果键", ev.effect.clone()),
                ("数值", ev.amount.to_string()),
            ];
            text = ev.text.clone();
        }
        Shop => {
            let offers = &db.shops[id];
            fields = vec![
                ("商品数量", offers.len().to_string()),
                (
                    "本塔使用",
                    if b.shop_id == *id { "是" } else { "否" }.into(),
                ),
            ];
            for (n, o) in offers.iter().enumerate() {
                text.push_str(&format!(
                    "{:02}    {}     /     {} +{}     /     基价 {} G\n",
                    n + 1,
                    o.0,
                    label(&o.2),
                    o.3,
                    o.4
                ))
            }
        }
        Audio | Atlas => {
            let asset = &db.assets[id];
            let kind = match x.kind {
                "bgm" => "背景音乐",
                "se" => "音效",
                "cast" => "角色",
                "tile" => "图块",
                _ => "背景",
            };
            fields = vec![("类型", kind.into()), ("文件", asset.path.clone())];
            text = format!("来源    {}\n许可    {}", asset.source, asset.license);
            if x.kind == "se" {
                text.push_str("\n\n右侧只统计公共事件中的显式音效引用。")
            }
        }
        Map => {}
    }
    Card { fields, text }
}
impl Art {
    fn thumbnail(&mut self, row: &Entry<'_>, zone: usize, x: i32, y: i32, size: i32) {
        match row.kind {
            "cast" => self.sprite(true, row.index, self.frame, x, y, size),
            "tile" => self.sprite(false, row.index, zone * 2 + self.frame, x, y, size),
            "background" => {
                let h = size * H / W;
                for j in 0..h {
                    for i in 0..size {
                        let from = ((j * H / h * W + i * W / size) * 4) as usize;
                        let to = (((y + (size - h) / 2 + j) * W + x + i) * 4) as usize;
                        self.pixels[to..to + 4].copy_from_slice(&self.backdrop[from..from + 4]);
                    }
                }
            }
            "bgm" | "se" => {
                let c = if row.kind == "bgm" { MINT } else { GOLD };
                for (j, a) in [2, 5, 3, 7, 4, 6, 2].iter().enumerate() {
                    let h = size * a / 10;
                    self.rect(
                        [
                            x + size * (j as i32 + 1) / 9,
                            y + (size - h) / 2,
                            (size / 16).max(2),
                            h,
                        ],
                        c,
                    );
                }
            }
            _ => {
                let (u, v) = (x + size / 2, y + size / 2);
                self.gem(u, v, size / 3, if row.kind == "事件" { MINT } else { ROSE });
                self.gem(u, v, size / 4, INK);
                self.gem(u, v, size / 9, PAPER);
            }
        }
    }
    pub(super) fn database(&mut self, g: &Game) {
        let tab = g.browser.tab;
        let rows = entries(g, tab);
        let name = match tab {
            Event => "公共事件",
            Atlas => "素材图集",
            Audio => "音乐与音效",
            _ => TABS[tab as usize].1,
        };
        let zone = g.tower.floors[g.view_floor].zone;
        self.directory_title(name, &rows.len().to_string());
        if rows.is_empty() {
            self.center(594, 373, 18, FAINT, "工程内暂无对应条目");
            return;
        }
        let index = g.browser.index().min(rows.len() - 1);
        let page = index / PAGE;
        for (j, row) in rows.iter().enumerate().skip(page * PAGE).take(PAGE) {
            let y = 137 + (j % PAGE) as i32 * 43;
            if j % 2 == 0 {
                self.rect([27, y, 224, 41], STRIPE)
            }
            let color = self.browse_row([27, y, 224, 41], format!("row:{j}"), j == index);
            self.thumbnail(row, zone, 36, y + 4, 32);
            self.line_fit(79, y + 12, 120, 16, color, row.name);
            let key = match row.kind {
                "bgm" => "BGM".into(),
                "se" => "SE".into(),
                _ if tab == Atlas => row.index.to_string(),
                _ => row
                    .symbol
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| format!("{:02}", j + 1)),
            };
            self.right(239, y + 13, 14, FAINT, &key);
        }
        self.pager(69, 708, "row", page, rows.len().div_ceil(PAGE), PAGE);
        let row = &rows[index];
        let card = card(g, row);
        self.rect([300, 99, 135, 135], INK);
        self.border([300, 99, 135, 135], LINE);
        self.thumbnail(row, zone, 304, 103, 128);
        self.line_fit(
            461,
            108,
            416,
            15,
            GOLD,
            &format!("{}    /    {:03}", name, index + 1),
        );
        self.line_fit(460, 145, 415, 25, PAPER, row.name);
        self.line_fit(
            461,
            194,
            tab_width(tab),
            16,
            FAINT,
            &format!("ID    {}", row.id),
        );
        if tab == Audio {
            let playing = g.browser.preview == row.id;
            self.button(
                [709, 179, 174, 44],
                if playing { "停止" } else { "预听" },
                "Enter",
                "ok",
                playing,
            );
        } else if tab == Atlas {
            let asset = &g.tower.project.db.assets[&row.id];
            self.line_fit(
                666,
                194,
                217,
                15,
                MINT,
                &format!("{}    /    {}", asset.path, asset.index),
            );
            self.prose(
                [302, 250, 585, 3],
                14,
                &card.text,
                g.browser.detail,
                "detail",
            );
            self.atlas_grid(&rows, index, zone);
        } else if matches!(row.kind, "cast" | "tile") {
            if let Some((id, _)) = g
                .tower
                .project
                .db
                .assets
                .iter()
                .find(|(_, a)| a.kind == row.kind && a.index == row.index)
            {
                self.button(
                    [752, 180, 130, 40],
                    "查看图集",
                    "",
                    &format!("find:{}:{id}", Atlas as usize),
                    false,
                );
            }
        }
        if tab != Atlas {
            for (k, (key, val)) in card.fields.iter().enumerate() {
                let x = 302 + (k % 3) as i32 * 197;
                let y = 264 + (k / 3) as i32 * 87;
                self.rect([x, y, 188, 77], STRIPE);
                self.bold(x + 15, y + 12, 14, FAINT, key);
                self.line_fit(
                    x + 15,
                    y + 39,
                    161,
                    19,
                    PAPER,
                    if val.is_empty() { "—" } else { val },
                );
            }
            let y = 286 + card.fields.len().div_ceil(3) as i32 * 87;
            self.band(302, y, "条目说明");
            self.prose(
                [303, y + 43, 578, (664 - y) / 24],
                17,
                &card.text,
                g.browser.detail,
                "detail",
            );
        }
        let links = locations(g, row);
        self.band(944, 96, "本塔引用");
        self.right(1244, 97, 14, FAINT, &format!("{} 处", links.len()));
        let p = g.browser.refs.min(links.len().saturating_sub(1) / PAGE);
        for (j, (f, _, pos)) in links.iter().enumerate().skip(p * PAGE).take(PAGE) {
            let y = 137 + (j % PAGE) as i32 * 43;
            if j % 2 == 0 {
                self.rect([939, y, 312, 41], STRIPE)
            }
            let color = self.browse_row([939, y, 312, 41], format!("jump:{j}"), false);
            self.bold(950, y + 12, 15, GOLD, &format!("{:02}F", f + 1));
            self.line_fit(1004, y + 12, 149, 16, color, &g.tower.floors[*f].name);
            self.right(1237, y + 12, 15, MINT, &format!("{pos}   >"));
        }
        if links.is_empty() {
            self.center(1095, 204, 15, FAINT, "本塔没有直接引用")
        } else {
            self.pager(1025, 708, "refs", p, links.len().div_ceil(PAGE), 1)
        }
    }
    fn atlas_grid(&mut self, rows: &[Entry<'_>], index: usize, zone: usize) {
        self.band(302, 337, "图集索引");
        self.right(
            885,
            338,
            14,
            FAINT,
            &format!("当前地图配色   /   {:02}", zone + 1),
        );
        for (j, row) in rows.iter().enumerate().take(96) {
            let x = 307 + (j % 12) as i32 * 48;
            let y = 375 + (j / 12) as i32 * 46;
            let b = [x, y, 44, 44];
            self.rect(b, INK);
            self.browse_row(b, format!("row:{j}"), j == index);
            self.thumbnail(row, zone, x + 3, y + 3, 38);
            if j == index {
                self.border(b, GOLD)
            }
        }
    }
}
fn tab_width(tab: Tab) -> i32 {
    match tab {
        Atlas => 194,
        Audio => 225,
        _ => 278,
    }
}
