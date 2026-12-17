use super::*;

pub(super) fn columns(n: usize) -> usize {
    (n as f32).sqrt().ceil() as usize
}

// Keep paths in the gutters, including links over intermediate nodes. Departure
// ports face down, arrival ports face left; reverse arcs use separate ports.
fn edge(a: &mut Art, (x, y): (i32, i32), (u, v): (i32, i32), lane: i32, color: u32) {
    let by = y + 6 + lane;
    let bx = u - 8 - lane;
    a.rect([x, y - 1, 2, by - y + 1], color);
    a.rect([x.min(bx), by, (x - bx).abs() + 2, 2], color);
    a.rect([bx, by.min(v), 2, (by - v).abs() + 2], color);
    a.rect([bx, v, u - bx, 2], color);
    for i in 0..5 {
        a.rect([u - 5 + i, v - 4 + i, 1, 10 - 2 * i], color);
    }
}

impl View {
    pub(super) fn graph(self, a: &mut Art, s: &Source) {
        let maps = &s.p.maps;
        let n = maps.len();
        let cols = columns(n);
        let rows = n.div_ceil(cols);
        let hx = (376 / cols as i32 - 17).min(110);
        let hy = (240 / rows as i32 - 13).min(38);
        let center = |f: usize| {
            let row = f / cols;
            let col = f % cols;
            let x = 41 + (2 * col + 1) * 752 / (2 * cols);
            let y = 191 + (2 * row + 1) * 480 / (2 * rows);
            (x as i32, y as i32)
        };
        a.rect([24, 138, 778, 596], PANEL);
        a.bold(44, 157, 19, PAPER, &format!("楼层索引    /    {n} 层"));
        a.text(379, 158, 17, MINT, "出向");
        a.text(448, 158, 17, GOLD, "入向");
        a.text(517, 158, 17, BLUE, "已访问");
        a.text(611, 158, 17, FAINT, "菱形标记快照所在层");
        let mut edges = BTreeSet::new();
        for (f, m) in maps.iter().enumerate() {
            for e in m.exits.values() {
                edges.insert((f, e.floor));
            }
        }
        for pass in 0..3 {
            for &(f, to) in &edges {
                let k = if f == self.floor {
                    2
                } else if to == self.floor {
                    1
                } else {
                    0
                };
                if k == pass {
                    let (x, y) = center(f);
                    let (u, v) = center(to);
                    edge(
                        a,
                        (x, y + hy),
                        (u - hx, v),
                        k * 2,
                        [LINE, GOLD, MINT][k as usize],
                    );
                }
            }
        }
        for f in 0..n {
            let (x, y) = center(f);
            let b = [x - hx, y - hy, hx * 2, hy * 2];
            let over = inside(b, a.pointer);
            let focus = self.floor == f;
            let c = if focus {
                MINT
            } else if s.r.rooms[f].visited {
                BLUE
            } else {
                FAINT
            };
            a.rect(b, if focus || over { 0x26495a } else { INK });
            a.border(b, if over { GOLD } else { c });
            let label = format!("F{:02}", f + 1);
            if hy >= 26 && hx >= 44 {
                a.center(x, y - 22, 18, c, &label);
                let name = summary(&maps[f].name);
                let available = 2 * hx - 14;
                let width = a.width(&name, 15, 0).min(available);
                a.fit(x - width / 2, y + 3, available, 15, PAPER, &name);
            } else {
                a.center(x, y - 10, 17, c, &label);
            }
            if f == s.r.floor {
                a.gem(x + hx - 4, y - hy + 3, 5, GOLD);
            }
            a.action(
                b,
                if focus {
                    "ok".to_owned()
                } else {
                    format!("floor:{f}")
                },
            );
        }
        a.text(
            44,
            693,
            16,
            FAINT,
            "同向出口合并显示  ·  右栏列出每条起落坐标",
        );
        button(a, [610, 684, 172, 37], "打开所选地图", "ok", true);
    }

    pub(super) fn grid(self, a: &mut Art, s: &Source) {
        let f = self.floor;
        let m = &s.p.maps[f];
        let current = &s.r.rooms[f];
        let room = if self.initial { &m.initial } else { current };
        a.rect([24, 138, 778, 596], PANEL);
        button(
            a,
            [39, 151, 78, 36],
            "前层",
            &format!("floor:{}", f.saturating_sub(1)),
            false,
        );
        a.fit(
            132,
            158,
            260,
            19,
            PAPER,
            &format!("F{:02}   {}", f + 1, summary(&m.name)),
        );
        button(
            a,
            [406, 151, 78, 36],
            "后层",
            &format!("floor:{}", (f + 1).min(s.p.maps.len() - 1)),
            false,
        );
        button(
            a,
            [496, 151, 134, 36],
            "快照位置",
            &cell(s.r.floor, s.r.pos),
            false,
        );
        button(
            a,
            [642, 151, 145, 36],
            if self.initial {
                "看运行快照"
            } else {
                "看初始布局"
            },
            "layer",
            false,
        );
        let (w, h) = (m.grid.0 as i32, m.grid.1 as i32);
        let size = 56.min(695 / w).min(455 / h);
        let left = 422 - size * w / 2;
        let top = 444 - size * h / 2;
        for i in 0..m.grid.area() {
            let (u, v) = m.grid.xy(i);
            let x = left + size * u as i32;
            let y = top + size * v as i32;
            let b = [x, y, size, size];
            if v == 0 {
                a.center(
                    x + size / 2,
                    y - 21,
                    14,
                    FAINT,
                    &((b'A' + u as u8) as char).to_string(),
                );
            }
            if u == 0 {
                a.right(x - 8, y + (size - 14) / 2, 14, FAINT, &(v + 1).to_string());
            }
            a.icon(room.ground[i] as usize, x, y, size);
            if room.objects[i] != 0 {
                a.icon(room.objects[i] as usize, x, y, size);
            }
            if (self.initial && i == m.start) || (!self.initial && f == s.r.floor && i == s.r.pos) {
                a.actor(15, x, y, size);
            }
            if current.tile(i) != m.initial.tile(i) {
                a.gem(x + 4, y + 4, 3, ROSE);
            }
            if m.exits.contains_key(&i) {
                a.border(b, BLUE);
            }
            if i == self.location(s.p) {
                a.border(b, GOLD);
                a.border([x + 1, y + 1, size - 2, size - 2], GOLD);
            } else if inside(b, a.pointer) {
                a.border(b, MINT);
            }
            a.action(b, format!("focus:{f}:{i}"));
        }
        a.bold(
            45,
            694,
            17,
            PAPER,
            if self.initial {
                "初始布局"
            } else {
                "运行快照"
            },
        );
        a.text(192, 694, 17, GOLD, "选中格");
        a.text(288, 694, 17, BLUE, "固定出口");
        a.text(409, 694, 17, ROSE, "图块变化");
        button(a, [634, 685, 152, 36], "查看全塔", "view:0", false);
    }

    pub(super) fn map_details(self, s: &Source, d: &mut Doc) {
        let f = self.floor;
        let m = &s.p.maps[f];
        let i = self.location(s.p);
        let r = &s.r.rooms[f];
        d.line(MINT, format!("F{:02}    /    {}", f + 1, m.name));
        if self.tab == 1 {
            d.line(GOLD, format!("{}   ·   初始 → 快照", m.grid.name(i)));
            for (label, room) in [("初始", &m.initial), ("快照", r)] {
                d.line(
                    PAPER,
                    format!(
                        "{label}  {}  ·  底 {} / 物 {}",
                        s.p.label(room.tile(i)),
                        room.ground[i],
                        room.objects[i]
                    ),
                );
            }
            if let Some(e) = m.exits.get(&i) {
                d.link(
                    format!("出口落点   {}", s.place(e.floor, e.at)),
                    cell(e.floor, e.at),
                );
            }
            let tile = if self.initial {
                m.initial.tile(i)
            } else {
                r.tile(i)
            };
            if s.p.enemy(tile).is_some() {
                d.link("查看敌人数据与战斗预估", format!("enemy:{}", tile - 32));
            }
            d.link(format!("图块 #{tile}  ·  查找引用"), format!("tile:{tile}"));
            for (j, t) in s
                .trace
                .iter()
                .rev()
                .enumerate()
                .filter(|(_, t)| t.floor == f && t.at == i)
            {
                d.link(
                    format!("本格记录 #{:03}  /  {}", s.trace.len() - j, t.rule),
                    format!("event:{j}"),
                );
            }
        } else {
            d.line(
                FAINT,
                format!(
                    "{} × {}   /   {}",
                    m.grid.0,
                    m.grid.1,
                    if r.visited { "已访问" } else { "未访问" }
                ),
            );
        }
        d.link(format!("起点   {}", m.grid.name(m.start)), cell(f, m.start));
        if !m.bgm.is_empty() {
            d.link(format!("背景音乐   {}", m.bgm), format!("track:{f}"));
        }
        d.line(GOLD, format!("固定出口    /    {}", m.exits.len()));
        for (&from, e) in &m.exits {
            d.link(
                format!(
                    "{}  →  {}  ·  定位起点",
                    m.grid.name(from),
                    s.place(e.floor, e.at)
                ),
                cell(f, from),
            );
            d.link(
                format!("       定位落点   {}", s.place(e.floor, e.at)),
                cell(e.floor, e.at),
            );
        }
        for (g, source) in s.p.maps.iter().enumerate() {
            for (&from, e) in &source.exits {
                if e.floor == f {
                    d.link(
                        format!(
                            "入向  {}  →  {}  ·  查来源",
                            s.place(g, from),
                            m.grid.name(e.at)
                        ),
                        cell(g, from),
                    );
                }
            }
        }
        d.line(GOLD, "适用规则  /  含全层");
        for (j, rule) in s.info.iter().enumerate().filter(|(_, q)| in_scope(q, f)) {
            d.link(rule.name, format!("rule:{j}"));
        }
        d.line(PAPER, &m.goal);
    }
}
