use super::*;

impl Source<'_> {
    pub(super) fn place(&self, f: usize, at: usize) -> String {
        match self.p.maps.get(f) {
            Some(m) if at < m.grid.area() => format!("F{:02}  {}", f + 1, m.grid.name(at)),
            _ => format!("越界  /  floor={f}  at={at}"),
        }
    }

    pub(super) fn rules(&self, b: &mut Book) {
        for rule in self.info {
            let count = self.trace.iter().filter(|t| t.rule == rule.id).count();
            let scope = if rule.floors.is_empty() {
                "全层".into()
            } else {
                format!("{} 层", rule.floors.len())
            };
            if !b.entry(
                rule.name,
                &format!("{scope}   ·   轨迹 {count} 条   /   {}", rule.id),
            ) {
                continue;
            }
            let d = &mut b.doc;
            d.line(MINT, format!("{}   /   {}", rule.name, rule.id));
            d.line(GOLD, "触发条件");
            d.line(PAPER, rule.when);
            d.line(GOLD, "执行效果");
            d.line(PAPER, rule.effect);
            d.line(GOLD, format!("关联楼层   /   {scope}"));
            for (f, m) in self
                .p
                .maps
                .iter()
                .enumerate()
                .filter(|(f, _)| in_scope(rule, *f))
            {
                let hits = self
                    .trace
                    .iter()
                    .filter(|t| t.rule == rule.id && t.floor == f)
                    .count();
                d.link(
                    format!("F{:02}   ·   轨迹 {hits} 条   /   {}", f + 1, m.name),
                    cell(f, m.start),
                );
            }
            d.line(GOLD, format!("命中记录   /   {count}"));
            for (i, t) in self
                .trace
                .iter()
                .rev()
                .enumerate()
                .filter(|(_, t)| t.rule == rule.id)
            {
                d.link(
                    format!(
                        "#{:03}   {}   /   {}",
                        self.trace.len() - i,
                        self.place(t.floor, t.at),
                        t.detail
                    ),
                    format!("event:{i}"),
                );
            }
        }
        if b.total == 0 {
            b.doc.line(FAINT, "未提供规则元数据。");
        }
    }

    pub(super) fn timeline(&self, b: &mut Book) {
        for (i, t) in self.trace.iter().rev().enumerate() {
            let where_ = self.place(t.floor, t.at);
            let seq = self.trace.len() - i;
            if !b.entry(&format!("#{seq:03}   {where_}   /   {}", t.rule), &t.detail) {
                continue;
            }
            let d = &mut b.doc;
            d.line(MINT, format!("记录 #{seq:03}    /    {}", t.rule));
            d.line(PAPER, &t.detail);
            if self
                .p
                .maps
                .get(t.floor)
                .is_some_and(|m| t.at < m.grid.area())
            {
                d.link(format!("定位到地图   /   {where_}"), cell(t.floor, t.at));
            } else {
                d.line(ROSE, where_);
            }
            if let Some((j, rule)) = self.info.iter().enumerate().find(|(_, q)| q.id == t.rule) {
                d.link(
                    format!("规则元数据   /   {}", rule.name),
                    format!("rule:{j}"),
                );
                d.line(GOLD, "触发条件");
                d.line(PAPER, rule.when);
                if t.detail.trim() != rule.effect.trim() {
                    d.line(GOLD, "声明效果");
                    d.line(PAPER, rule.effect);
                }
            } else {
                d.line(ROSE, "无对应规则元数据");
            }
            let mut same_cell = false;
            for (j, other) in self.trace.iter().rev().enumerate() {
                if i != j && (t.floor, t.at) == (other.floor, other.at) {
                    if !same_cell {
                        d.line(GOLD, "同一坐标的其他记录");
                        same_cell = true;
                    }
                    d.link(
                        format!("#{:03}   /   {}", self.trace.len() - j, other.rule),
                        format!("event:{j}"),
                    );
                }
            }
            d.line(FAINT, "编号按当前保留窗口计算；定位不回滚运行状态。");
        }
        if b.total == 0 {
            b.doc.line(
                FAINT,
                "当前路线暂无运行记录。载入含有规则记录的录像后刷新。",
            );
        }
    }

    pub(super) fn tiles(&self) -> BTreeSet<u8> {
        let mut ids: BTreeSet<_> = self.p.labels.keys().copied().collect();
        for room in self
            .p
            .maps
            .iter()
            .map(|m| &m.initial)
            .chain(self.r.rooms.iter())
        {
            ids.extend(room.ground.iter().chain(&room.objects).copied());
        }
        ids.extend((0..self.p.enemies.len()).map(|i| 32 + i as u8));
        ids
    }

    fn occurrences(&self, tile: u8, floor: Option<usize>, d: &mut Doc) {
        d.line(GOLD, "表层图块引用   /   初始或快照");
        for (f, m) in self.p.maps.iter().enumerate() {
            if floor.is_some_and(|selected| selected != f) {
                continue;
            }
            let mut hits = vec![];
            for i in 0..m.grid.area() {
                let before = m.initial.tile(i) == tile;
                let now = self.r.rooms[f].tile(i) == tile;
                if before || now {
                    hits.push((i, before, now));
                }
            }
            if hits.is_empty() {
                continue;
            }
            if hits.len() > 8 && floor.is_none() {
                d.link(
                    format!("F{:02}  ·  展开 {} 格   /   {}", f + 1, hits.len(), m.name),
                    format!("refs:{f}"),
                );
                continue;
            }
            d.line(
                FAINT,
                format!("F{:02}  ·  {} 格   /   {}", f + 1, hits.len(), m.name),
            );
            for (i, before, now) in hits {
                let source = if before && now {
                    "两者"
                } else if before {
                    "仅初始"
                } else {
                    "仅快照"
                };
                d.link(format!("{}   /   {source}", self.place(f, i)), cell(f, i));
            }
        }
    }

    pub(super) fn database(&self, kind: usize, floor: Option<usize>, b: &mut Book) {
        let p = self.p;
        match kind {
            0 => {
                for (i, e) in p.enemies.iter().enumerate() {
                    let stats = format!("生命 {}   攻击 {}   防御 {}", e.hp, e.atk, e.def);
                    if b.entry(&e.name, &stats) {
                        let d = &mut b.doc;
                        d.line(MINT, format!("#{}   /   {}", i + 32, e.name));
                        d.line(PAPER, stats);
                        d.line(PAPER, format!("金币 {}   经验 {}", e.gold, e.xp));
                        d.line(PAPER, e.traits());
                        let report = crate::battle::forecast(&self.r.hero, e);
                        d.line(GOLD, "基于快照角色的战斗预估");
                        d.line(PAPER, report.summary);
                        self.occurrences(32 + i as u8, floor, d);
                    }
                }
            }
            1 => {
                for t in self.tiles() {
                    let title = format!("#{t}    {}", p.label(t));
                    let src = if p.labels.contains_key(&t) {
                        "工程标签"
                    } else {
                        "系统解析"
                    };
                    if b.entry(&title, src) {
                        b.doc.line(MINT, title);
                        if p.enemy(t).is_some() {
                            b.doc.link("敌人详情", format!("enemy:{}", t - 32));
                        }
                        self.occurrences(t, floor, &mut b.doc);
                    }
                }
            }
            2 => {
                for (id, scene) in &p.scenes {
                    if b.entry(id, &scene.speaker) {
                        b.doc.line(MINT, id);
                        b.doc.line(GOLD, &scene.speaker);
                        for line in &scene.lines {
                            b.doc.line(PAPER, line);
                        }
                        for (j, choice) in scene.choices.iter().enumerate() {
                            b.doc.line(GOLD, format!("选项 {}   /   {choice}", j + 1));
                        }
                    }
                }
            }
            3 => {
                for (i, line) in p.help.iter().enumerate() {
                    if b.entry(&format!("帮助  {:02}", i + 1), line) {
                        b.doc.line(PAPER, line);
                    }
                }
            }
            _ => {
                if b.entry(&p.title, &p.id) {
                    b.doc.line(MINT, &p.title);
                    b.doc.line(PAPER, &p.subtitle);
                    b.doc.line(PAPER, &p.en);
                    b.doc
                        .line(GOLD, format!("ID  {}   /   v{}", p.id, p.version));
                    b.doc
                        .line(FAINT, format!("工程签名   {:016x}", p.signature));
                    b.doc.line(
                        PAPER,
                        format!(
                            "地图 {}   段落 {}   规则 {}",
                            p.maps.len(),
                            p.scenes.len(),
                            self.info.len()
                        ),
                    );
                }
                if b.entry("运行快照", &self.place(self.r.floor, self.r.pos)) {
                    let r = self.r;
                    b.doc.link("定位角色", cell(r.floor, r.pos));
                    b.doc.line(
                        PAPER,
                        format!(
                            "步数 {}   战斗 {}   生命 {} → {}",
                            r.steps, r.fights, p.start.hp, r.hero.hp
                        ),
                    );
                    b.doc.line(GOLD, "近期日志");
                    for line in &r.log {
                        b.doc.line(PAPER, line);
                    }
                }
            }
        }
    }
}
