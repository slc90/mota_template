use super::*;

pub(super) fn theme(g: &Game, f: usize) -> &str {
    let r = &g.tower.floors[f];
    if r.bgm.is_empty() {
        &g.tower.book.themes[r.zone]
    } else {
        &r.bgm
    }
}

// A bound event takes priority over the underlying tile; each coordinate
// appears only once. CELLS is the non-spatial on-enter trigger.
pub(super) fn events(g: &Game) -> Vec<(usize, u8)> {
    let f = g.view_floor;
    let r = &g.tower.floors[f];
    let b = &g.tower.book;
    let mut rows = Vec::new();
    if r.events.contains_key("enter") {
        rows.push((CELLS, 0))
    }
    for (i, c) in g.draft.grid(r, f).into_iter().enumerate() {
        let group = if r.events.contains_key(&coord(i)) {
            0
        } else if "WPMxX~><".contains(c) {
            1
        } else if b.enemies.contains_key(&c) {
            3
        } else if b.items.contains_key(&c) {
            4
        } else if ".#@".contains(c) {
            continue;
        } else {
            2
        };
        rows.push((i, group));
    }
    rows.sort_by_key(|row| row.1);
    rows
}
impl Art {
    pub(super) fn map_page(&mut self, g: &Game) {
        let f = g.view_floor;
        let t = &g.tower;
        let r = &t.floors[f];
        let grid = g.draft.grid(r, f);
        self.floor_tree(g);
        self.line_fit(
            296,
            90,
            326,
            19,
            PAPER,
            &format!("{:02}F    /    {}", f + 1, r.name),
        );
        let music = theme(g, f);
        let playing = g.browser.preview == music;
        self.line_fit(
            636,
            93,
            165,
            14,
            if playing { MINT } else { FAINT },
            &format!("BGM   {music}"),
        );
        self.button(
            [811, 84, 84, 33],
            if playing { "停止" } else { "预听" },
            "",
            "listen",
            playing,
        );
        const S: i32 = 52;
        let (ox, oy) = (319, 153);
        let span = S * N as i32;
        self.rect([ox - 4, oy - 4, span + 8, span + 8], INK);
        self.border([ox - 4, oy - 4, span + 8, span + 8], TRIM);
        for j in 0..N {
            self.center(
                ox + S * j as i32 + 26,
                126,
                13,
                FAINT,
                &((b'A' + j as u8) as char).to_string(),
            );
            self.center(296, oy + S * j as i32 + 19, 13, FAINT, &(j + 1).to_string());
        }
        let original = r.cells();
        for (i, &c) in grid.iter().enumerate() {
            let (x, y) = (ox + S * (i % N) as i32, oy + S * (i / N) as i32);
            let b = [x, y, S, S];
            self.sprite(
                false,
                (i * 17 + i / 5 + f) % 4,
                2 * r.zone + self.frame,
                x,
                y,
                S,
            );
            if c != '#' && c != '/' {
                if i < N || grid[i - N] == '#' {
                    self.shade([x, y, S, 5], INK, 110)
                }
                if i % N == 0 || grid[i - 1] == '#' {
                    self.shade([x, y, 4, S], INK, 90)
                }
            }
            let pad = if t.book.items.contains_key(&c) { 5 } else { 0 };
            self.sample(g, f, c, i, x + pad, y + pad, S - 2 * pad);
            let pos = coord(i);
            if r.events.contains_key(&pos) {
                self.gem(x + 10, y + 10, 7, INK);
                self.gem(x + 10, y + 10, 5, MINT)
            }
            if original[i] != c {
                self.gem(x + S - 10, y + 10, 5, ROSE)
            }
            self.action(b, pos);
            if inside(b, self.pointer) {
                self.border(b, MINT);
                self.shade(b, MINT, 28)
            }
            if i == g.focus {
                self.border(b, INK);
                self.border([x + 1, y + 1, S - 2, S - 2], GOLD);
                for a in [0, 1] {
                    for b in [0, 1] {
                        self.rect([x + 1 + 38 * a, y + 1 + 47 * b, 12, 3], GOLD);
                        self.rect([x + 1 + 47 * a, y + 1 + 38 * b, 3, 12], GOLD);
                    }
                }
            }
        }
        self.line_fit(
            298,
            734,
            335,
            13,
            FAINT,
            &format!("floors/{}.json", t.book.floors[f]),
        );
        self.gem(692, 741, 4, MINT);
        self.bold(704, 734, 13, MINT, "公共事件");
        self.gem(793, 741, 4, ROSE);
        self.bold(805, 734, 13, ROSE, "草稿改动");
        self.cell_detail(g, &grid);
        self.event_list(g, &grid);
        self.rect([942, 606, 306, 1], LINE);
        self.bold(944, 620, 16, GOLD, "地图草稿");
        self.right(
            1245,
            621,
            14,
            FAINT,
            &format!(
                "取样  {}    /    只另存，不覆盖",
                g.draft.brush.unwrap_or('—')
            ),
        );
        for (n, (name, key, cmd)) in [
            ("取样", "C", "copy"),
            ("放置", "V", "paste"),
            ("清空", "Del", "clear"),
            ("撤回", "Z", "undo"),
            ("导出本层草稿", "E", "export"),
        ]
        .iter()
        .enumerate()
        {
            self.button(
                [
                    943 + 104 * (n % 3) as i32,
                    650 + 48 * (n / 3) as i32,
                    if n == 4 { 200 } else { 96 },
                    38,
                ],
                name,
                key,
                cmd,
                false,
            );
        }
    }
    fn floor_tree(&mut self, g: &Game) {
        let t = &g.tower;
        let f = g.view_floor;
        let r = &t.floors[f];
        self.directory_title("楼层目录", &format!("{} 层", t.floors.len()));
        let chapters: Vec<_> = (0..t.book.chapters.len())
            .filter_map(|z| t.floors.iter().position(|room| room.zone == z))
            .collect();
        let at = chapters
            .iter()
            .position(|&j| t.floors[j].zone == r.zone)
            .unwrap_or(0);
        self.rect([29, 131, 220, 40], INK);
        self.line_fit(
            38,
            142,
            140,
            16,
            GOLD,
            &format!("{:02}   {}", r.zone + 1, t.book.chapters[r.zone]),
        );
        if chapters.len() > 1 {
            for (x, s) in [(181, "<"), (215, ">")] {
                let dest = chapters[step(at, chapters.len(), s == "<")];
                self.button([x, 135, 31, 32], s, "", &format!("floor:{dest}"), false);
            }
        }
        let floors: Vec<_> = t
            .floors
            .iter()
            .enumerate()
            .filter_map(|(j, floor)| (floor.zone == r.zone).then_some(j))
            .collect();
        let page = floors.iter().position(|&j| j == f).unwrap_or(0) / ROWS;
        let list = &floors[page * ROWS..];
        self.rect([41, 171, 1, 39 * list.len().min(ROWS) as i32 - 9], LINE);
        for (j, &i) in list.iter().take(ROWS).enumerate() {
            let y = 182 + j as i32 * 39;
            self.rect([41, y + 17, 12, 1], LINE);
            self.gem(41, y + 17, 3, if f == i { GOLD } else { LINE });
            let c = self.browse_row([55, y, 193, 35], format!("floor:{i}"), f == i);
            self.bold(
                65,
                y + 10,
                14,
                if f == i { GOLD } else { FAINT },
                &format!("{:02}F", i + 1),
            );
            self.line_fit(112, y + 9, 130, 16, c, &t.floors[i].name);
        }
        let pages = floors.len().div_ceil(ROWS);
        if pages > 1 {
            for (x, s) in [(70, "<"), (177, ">")] {
                let dst = floors[step(page, pages, s == "<") * ROWS];
                self.button([x, 457, 30, 28], s, "", &format!("floor:{dst}"), false);
            }
            self.center(138, 463, 14, FAINT, &format!("{} / {pages}", page + 1));
        } else {
            self.button([31, 451, 103, 35], "上一层", "", "left", false);
            self.button([144, 451, 103, 35], "下一层", "", "right", false);
        }
        self.band(32, 507, "楼层记录");
        let mut s = format!("初访  /  {}", r.intro);
        if !r.hint.is_empty() {
            s.push_str(&format!("\n提示  /  {}", r.hint))
        }
        if !r.after.is_empty() {
            s.push_str(&format!("\n战后  /  {}", r.after))
        }
        self.prose([32, 545, 213, 7], 15, &s, g.browser.notes, "notes");
    }
    fn event_list(&mut self, g: &Game, grid: &[char]) {
        let events = events(g);
        let count = events.len().div_ceil(ROWS);
        let p = g.browser.event_page.min(count.saturating_sub(1));
        self.rect([942, 288, 306, 1], LINE);
        self.bold(944, 307, 16, GOLD, &format!("本层事件   {}", events.len()));
        self.pager(1107, 302, "events", p, count, 1);
        let f = g.view_floor;
        let r = &g.tower.floors[f];
        for (j, &(i, group)) in events.iter().skip(p * ROWS).take(ROWS).enumerate() {
            let y = 342 + j as i32 * 37;
            let pos = if i == CELLS { "enter".into() } else { coord(i) };
            let name = if let Some(id) = r.events.get(&pos) {
                g.tower
                    .project
                    .db
                    .events
                    .get(id)
                    .map_or_else(|| id.clone(), |ev| ev.name.clone())
            } else if let Some(e) = g.tower.book.enemies.get(&grid[i]) {
                e.0.clone()
            } else {
                info(g, f, grid[i], true).0
            };
            if j % 2 == 0 {
                self.rect([940, y, 308, 35], STRIPE)
            }
            let color = self.browse_row([940, y, 308, 35], pos.clone(), i == g.focus);
            self.bold(
                950,
                y + 10,
                14,
                FAINT,
                if i == CELLS { "入层" } else { &pos },
            );
            if i == CELLS {
                self.gem(1007, y + 17, 5, MINT)
            } else {
                self.sample(g, f, grid[i], i, 993, y + 3, 28)
            }
            self.line_fit(1031, y + 9, 157, 15, color, &name);
            self.right(
                1237,
                y + 10,
                14,
                [MINT, GOLD, FAINT, ROSE, BLUE][group as usize],
                ["公共", "交互", "地形", "怪物", "道具"][group as usize],
            );
        }
        if events.is_empty() {
            self.center(1095, 418, 15, FAINT, "本层无事件")
        }
    }
    fn cell_detail(&mut self, g: &Game, grid: &[char]) {
        let f = g.view_floor;
        let i = g.focus;
        let c = grid[i];
        let t = &g.tower;
        let b = &t.book;
        let r = &t.floors[f];
        let db = &t.project.db;
        let (name, mut desc) = if let Some(e) = b.enemies.get(&c) {
            (e.0.clone(), String::new())
        } else {
            info(g, f, c, true)
        };
        self.sprite(false, 0, r.zone * 2 + self.frame, 944, 92, 64);
        self.sample(g, f, c, i, 944, 92, 64);
        self.line_fit(1022, 96, 142, 19, PAPER, &name);
        self.bold(1022, 130, 15, FAINT, &format!("{}    /    {c}", coord(i)));
        let mut target = None;
        if let Some(e) = b.enemies.get(&c) {
            let mut run = g.run.clone();
            run.floor = f;
            run.grids[f] = grid.to_vec();
            let report = t.fight(&run, i);
            let fmt = |n: Option<i32>| n.map_or_else(|| "—".into(), |v| v.to_string());
            desc = format!(
                "{}   生命 {}    攻 {}    防 {}    金 {}\n损血 {}   {}    援军 {}\n临界 {}    减伤 {}    防御收益 {}",
                e.6,
                e.2,
                e.3,
                e.4,
                e.5,
                fmt(report.loss),
                if t.hooks.analyze.is_none() {
                    "战斗插件未装载".to_string()
                } else if report.safe {
                    "安全".to_string()
                } else if report.loss.is_none() {
                    format!("破防需攻击 +{}", report.need)
                } else {
                    "致命".to_string()
                },
                report.support.len(),
                fmt(report.critical),
                fmt(report.saving),
                fmt(report.benefit)
            );
            target = Some((Monster, c.to_string()));
        } else if b.items.contains_key(&c) {
            target = Some((Item, c.to_string()))
        } else if let Some((id, _)) = db.actors.iter().find(|(_, a)| a.symbol == c) {
            target = Some((Actor, id.clone()))
        }
        if c == 'W' && !r.gifts.is_empty() {
            desc.push_str(&format!(
                "\n赠礼   {}",
                r.gifts
                    .iter()
                    .filter_map(|k| b.items.get(k))
                    .map(|it| it.0.as_str())
                    .collect::<Vec<_>>()
                    .join(" / ")
            ))
        }
        if c == 'P' {
            desc.push_str(&format!("\n结局   {} / {}", b.complete[0], b.ending[0]))
        }
        if c == 'M' {
            target = Some((Shop, b.shop_id.clone()))
        }
        if let Some(id) = r.events.get(&coord(i)) {
            target = Some((Event, id.clone()));
            if let Some(ev) = db.events.get(id) {
                desc = format!("公共事件   {}\n{}\n{}", ev.name, ev.text, desc)
            }
        }
        if let Some((kind, id)) = target {
            self.button(
                [1170, 102, 77, 36],
                "查资料",
                "",
                &format!("find:{}:{id}", kind as usize),
                false,
            );
        }
        self.prose([944, 171, 303, 4], 15, &desc, g.browser.detail, "detail");
    }
}
