use super::*;

impl Source<'_> {
    pub(super) fn sounds(&self, b: &mut Book) {
        for (i, id) in self.audio.iter().enumerate() {
            let kind = if music(self.p, id) {
                "背景音乐   /   循环"
            } else {
                "音效   /   单次"
            };
            if !b.entry(id, kind) {
                continue;
            }
            let d = &mut b.doc;
            d.line(MINT, format!("audio/{id}.wav"));
            d.line(FAINT, kind);
            d.link("开始预听", format!("play:{i}"));
            d.link("停止循环音乐", "stop");
            if music(self.p, id) {
                d.line(GOLD, "工程引用");
                if self.p.title_music == *id {
                    d.line(PAPER, "标题音乐");
                }
                if self.p.ending_music == *id {
                    d.line(PAPER, "终幕音乐");
                }
                for (f, m) in self.p.maps.iter().enumerate().filter(|(_, m)| &m.bgm == id) {
                    d.link(format!("F{:02}   /   {}", f + 1, m.name), cell(f, m.start));
                }
            } else {
                d.line(FAINT, "音效由运行时调用，不推断静态引用。");
            }
        }
        if b.total == 0 {
            b.doc.line(
                FAINT,
                "未发现音频。请检查工程下的 audio 目录、读取权限与 .wav 扩展名。",
            );
        }
    }

    pub(super) fn check(&self, b: &mut Book) {
        let p = self.p;
        let mut issue = |title: &str, detail: String, link: String| {
            if b.entry(title, &detail) {
                b.doc.line(ROSE, title);
                b.doc.line(PAPER, detail);
                if !link.is_empty() {
                    b.doc.link("查看来源", link);
                }
            }
        };
        let mut ids = BTreeSet::new();
        for (i, q) in self.info.iter().enumerate() {
            let link = format!("rule:{i}");
            if q.id.trim().is_empty() || !ids.insert(q.id) {
                issue(
                    "规则标识为空或重复",
                    format!("{}  /  {}", q.id, q.name),
                    link.clone(),
                );
            }
            let mut scope = BTreeSet::new();
            for &f in &q.floors {
                if f >= p.maps.len() || !scope.insert(f) {
                    issue(
                        "规则楼层越界或重复",
                        format!("{}  /  floor={f}（零基）", q.id),
                        link.clone(),
                    );
                }
            }
        }
        for (i, t) in self.trace.iter().rev().enumerate() {
            let source = format!("{}   /   {}", t.rule, self.place(t.floor, t.at));
            if !p.maps.get(t.floor).is_some_and(|m| t.at < m.grid.area()) {
                issue("轨迹位置越界", source.clone(), format!("event:{i}"));
            }
            match self.info.iter().find(|q| q.id == t.rule) {
                None => issue("轨迹缺少规则元数据", source, format!("event:{i}")),
                Some(q) if !in_scope(q, t.floor) => {
                    issue("轨迹不在声明楼层内", source, format!("event:{i}"))
                }
                _ => (),
            }
        }
        for (name, id) in [("标题", &p.title_music), ("终幕", &p.ending_music)] {
            if !id.is_empty() && !self.audio.contains(id) {
                issue("音乐文件缺失", format!("{name} / {id}.wav"), String::new());
            }
        }
        let mut reached = BTreeSet::new();
        let mut stack = vec![0usize];
        while let Some(f) = stack.pop() {
            if reached.insert(f) {
                stack.extend(p.maps[f].exits.values().map(|e| e.floor));
            }
        }
        for (f, m) in p.maps.iter().enumerate() {
            if !m.bgm.is_empty() && !self.audio.contains(&m.bgm) {
                issue(
                    "背景音乐标识无效或文件缺失",
                    format!("F{:02}  /  {}.wav", f + 1, m.bgm),
                    cell(f, m.start),
                );
            }
            if !reached.contains(&f) {
                issue(
                    "提示 · 无固定出口路径",
                    format!("F{:02} 从首层按固定出口无法到达；未计入脚本传送。", f + 1),
                    cell(f, m.start),
                );
            }
            for i in 0..m.grid.area() {
                let t = self.r.rooms[f].tile(i);
                if (32..=43).contains(&t) && p.enemy(t).is_none() {
                    issue(
                        "快照缺少敌人定义",
                        format!("{}   /   图块 #{t}", self.place(f, i)),
                        cell(f, i),
                    );
                }
                if matches!(t, 10..=12) && !m.exits.contains_key(&i) {
                    issue(
                        "提示 · 快照出口未绑定固定链接",
                        self.place(f, i),
                        cell(f, i),
                    );
                }
            }
        }
        if let Some(id) = &self.r.scene {
            if !p.scenes.contains_key(id) {
                issue("快照引用未知段落", id.clone(), String::new());
            }
        }
        let exits: usize = p.maps.iter().map(|m| m.exits.len()).sum();
        let tracks = p.maps.iter().filter(|m| !m.bgm.is_empty()).count();
        b.doc.line(GOLD, "检查范围   /   点击查看数据来源");
        b.doc.link(
            format!("固定出口路径    /    {} 层 · {exits} 个出口", p.maps.len()),
            "view:0",
        );
        b.doc.link(
            format!("规则标识与楼层    /    {} 条声明", self.info.len()),
            "view:2",
        );
        b.doc.link(
            format!("运行坐标与规则引用    /    {} 条轨迹", self.trace.len()),
            "view:3",
        );
        b.doc.link(
            format!(
                "地图配乐    /    {tracks} 处引用 · 目录中共 {} 个音频文件",
                self.audio.len()
            ),
            "view:6",
        );
        b.doc.link(
            "快照敌人、出口与活动段落    /    定位角色",
            cell(self.r.floor, self.r.pos),
        );
        b.doc.line(GOLD, "检查边界");
        b.doc
            .line(FAINT, "仅检查已加载的数据和保留的轨迹，不执行脚本。");
        b.doc.line(FAINT, "不验证音频解码，也不判定通关可行性。");
    }
}
