use super::*;

pub(super) fn left(a: &mut Art, p: &Project, r: &Run) {
    let h = &r.hero;
    let (atk, def) = h.power();
    let (ma, md) = h.magic();
    frame(a, [16, 20, 234, 426]);
    a.rect([24, 28, 218, 78], SLATE);
    a.actor(15, 32, 32, 68);
    a.fit(114, 40, 122, 21, WHITE, &format!("Lv. {:02}", h.level));
    a.fit(
        114,
        72,
        122,
        16,
        LIGHT,
        &format!("经验  {} / {}", h.xp, Hero::LEVEL_XP),
    );
    a.bold(36, 129, 18, PAPER, "生命");
    let hp = h.hp.to_string();
    let color = if h.hp < 100 { ROSE } else { LIGHT };
    if a.width(&hp, 30, 1) > 147 {
        a.fit(83, 124, 146, 23, color, &hp);
    } else {
        a.right(228, 117, 30, color, &hp);
    }
    a.rect([36, 158, 194, 2], GLASS);
    for i in 0..25 {
        a.rect([36 + i * 8, 158, 2, if i % 6 == 0 { 7 } else { 4 }], LIGHT);
    }
    for (i, (label, value, c)) in [
        ("攻击", atk, SUN),
        ("防御", def, WHITE),
        ("魔攻", ma, BLUE),
        ("魔防", md, LIGHT),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 34 + (i % 2) as i32 * 105;
        let y = 181 + (i / 2) as i32 * 64;
        a.text(x, y, 16, DIM, label);
        a.fit(x, y + 22, 92, 24, c, &value.to_string());
    }
    a.rect([128, 181, 1, 106], EDGE);
    a.icon(23, 32, 303, 32);
    a.fit(72, 308, 154, 19, SUN, &format!("{}  金币", h.gold));
    a.text(36, 348, 16, DIM, "能量");
    for i in 0..Hero::MAX_ENERGY {
        let u = 84 + i * 24 + (i / Hero::SKILL_COST) * 4;
        a.rect([u, 350, 19, 12], if i < h.energy { GLASS } else { SLATE });
        a.rect([u, 350, 19, 2], if i < h.energy { LIGHT } else { EDGE });
    }
    paragraph(a, [36, 383, 194, 49], 16, PAPER, &h.status());

    frame(a, [16, 460, 234, 144]);
    for (i, (id, count)) in [
        (18, h.keys[0]),
        (19, h.keys[1]),
        (24, h.supplies),
        (25, h.picks),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 28 + (i % 2) as i32 * 106;
        let y = 470 + (i / 2) as i32 * 42;
        a.icon(id, x, y, 38);
        a.fit(
            x + 44,
            y + 7,
            54,
            19,
            if count > 0 { WHITE } else { DIM },
            &count.to_string(),
        );
    }
    a.icon(26, 32, 556, 32);
    a.fit(
        72,
        563,
        154,
        16,
        if h.can_fly() { LIGHT } else { DIM },
        &format!(
            "{} · {}",
            p.label(26),
            if h.can_fly() {
                "已启用"
            } else {
                "未获得"
            }
        ),
    );
    frame(a, [16, 618, 234, 162]);
    heading(a, 34, 635, 198, "当前目标");
    paragraph(a, [34, 669, 198, 61], 17, WHITE, &p.maps[r.floor].goal);
    a.fit(34, 744, 198, 16, SUN, &r.badge);
}

pub(super) fn right(a: &mut Art, p: &Project, r: &Run, v: &View, hover: Option<usize>) {
    frame(a, [1014, 20, 250, 304]);
    if let Some(i) = hover {
        inspect(a, p, r, i);
    } else {
        a.fit(1032, 40, 214, 22, PAPER, &p.title);
        a.rect([1032, 80, 214, 1], BRASS);
        paragraph(a, [1032, 102, 214, 117], 17, LIGHT, &r.hint);
        a.fit(1032, 237, 214, 15, DIM, "悬停查看详情 · 点击前往");
        a.fit(
            1032,
            273,
            214,
            16,
            WHITE,
            &format!("本层剩余  {}  种敌人", r.monsters().len()),
        );
    }
    frame(a, [1014, 338, 250, 182]);
    heading(a, 1032, 354, 214, "最近记录");
    for (i, log) in r.log.iter().take(4).enumerate() {
        let t = 391 + 30 * i as i32;
        a.rect([1032, t + 7, 4, 4], if i == 0 { SUN } else { EDGE });
        a.fit(1045, t, 201, 16, if i == 0 { PAPER } else { DIM }, log);
    }
    if r.log.is_empty() {
        a.text(1032, 391, 16, DIM, "暂无记录");
    }
    let keys = [
        ("book", "X  手册", false),
        ("bag", "B  背包", false),
        ("fly", "G  飞行", r.hero.can_fly()),
        ("time", "T  时间", false),
        ("loss", "L  损血", v.loss),
        ("details", "V  临界", v.critical),
        ("undo", "U  撤销", v.can_undo),
        ("redo", "Y  重做", v.can_redo),
        ("save", "F5  存档", false),
        ("load", "F9  读档", false),
        ("help", "H  帮助", false),
        ("back", "Esc  菜单", false),
    ];
    for (i, (cmd, text, on)) in keys.into_iter().enumerate() {
        let b = [1014 + i as i32 % 2 * 128, 536 + i as i32 / 2 * 42, 122, 35];
        button(a, b, cmd, text, on);
    }
}

fn inspect(a: &mut Art, p: &Project, r: &Run, i: usize) {
    let m = &p.maps[r.floor];
    let id = if i == r.pos { 15 } else { r.room().tile(i) };
    let path = r.path(p, i);
    a.actor(id as usize, 1028, 34, 60);
    a.fit(1100, 40, 144, 19, WHITE, p.label(id));
    let route = if i == r.pos {
        "当前位置".into()
    } else {
        path.map_or_else(|| "暂不可达".into(), |steps| format!("{} 步", steps.len()))
    };
    a.fit(
        1100,
        70,
        144,
        15,
        DIM,
        &format!("{}  /  {route}", m.grid.name(i)),
    );
    a.rect([1032, 105, 214, 1], EDGE);
    if let Some(e) = p.enemy(id) {
        let f = forecast(&r.hero, e);
        a.fit(
            1032,
            118,
            214,
            16,
            WHITE,
            &format!("生命 {}   攻 {}   防 {}", e.hp, e.atk, e.def),
        );
        a.fit(
            1032,
            146,
            214,
            16,
            SUN,
            &format!("金币 +{}   经验 +{}", e.gold, e.xp),
        );
        paragraph(a, [1032, 174, 214, 46], 16, DIM, &e.traits());
        a.fit(1032, 231, 214, 18, preview::risk(&f), &f.summary);
        a.fit(1032, 266, 214, 15, BLUE, &preview::critical(&f));
        a.fit(1032, 290, 214, 14, DIM, "X 打开手册模拟收益");
    } else {
        let mut sim = r.hero.clone();
        let desc = if let Some(exit) = m.exits.get(&i) {
            format!("通往  {}", p.maps[exit.floor].name)
        } else if let Ok(effect) = sim.take(id) {
            effect
        } else if i == r.pos {
            sim.status()
        } else {
            p.label(id).to_owned()
        };
        paragraph(a, [1032, 125, 214, 70], 17, LIGHT, &desc);
        paragraph(a, [1032, 213, 214, 89], 16, DIM, &r.hint);
    }
}

pub(super) fn time(a: &mut Art, p: &Project, r: &Run, v: &View) {
    frame(a, [1014, 20, 250, 760]);
    heading(a, 1032, 43, 214, "时间回放");
    a.fit(
        1032,
        92,
        214,
        22,
        WHITE,
        &format!("{} / {} 回合", v.turn, v.total),
    );
    let d = (214.0 * (v.turn as f64 / v.total.max(1) as f64).min(1.0)) as i32;
    a.rect([1032, 138, 214, 4], EDGE);
    a.rect([1032, 138, d, 4], LIGHT);
    a.gem(1032 + d, 140, 6, SUN);
    for x in 0..=107 {
        let turn = (v.total * x + 53) / 107;
        a.action([1031 + x as i32 * 2, 128, 2, 25], format!("seek:{turn}"));
    }
    a.fit(
        1032,
        166,
        214,
        16,
        DIM,
        &format!("节点 {}   ·   {} 倍速", v.node, v.speed),
    );
    paragraph(a, [1032, 206, 214, 72], 17, PAPER, &v.time_label);
    if let Some(s) = r
        .end
        .as_ref()
        .or(r.scene.as_ref())
        .and_then(|key| p.scenes.get(key))
    {
        a.fit(1032, 292, 214, 17, SUN, &s.speaker);
        paragraph(
            a,
            [1032, 324, 214, 82],
            16,
            LIGHT,
            "本回合的文字已展开。左右键逐回合查看，空格可暂停。",
        );
        let body = s.lines.join("\n");
        let h =
            (130 + (body.chars().count() as i32 / 32 + s.lines.len() as i32) * 27).clamp(205, 600);
        frame(a, [284, 738 - h, 712, h]);
        a.fit(310, 762 - h, 640, 21, SUN, &s.speaker);
        paragraph(a, [310, 806 - h, 660, h - 86], 19, WHITE, &body);
    } else {
        paragraph(a, [1032, 292, 214, 114], 16, LIGHT, &r.hint);
    }
    let branch = format!("Tab   线路 {} / {}", v.branch + 1, v.branches.max(1));
    button(a, [1032, 418, 214, 38], "tab", &branch, false);
    for (i, (cmd, name)) in [
        ("home", "首步"),
        ("end", "末步"),
        ("left", "← 上一步"),
        ("right", "下一步 →"),
        ("down", "↓ 减速"),
        ("up", "↑ 加速"),
    ]
    .into_iter()
    .enumerate()
    {
        button(
            a,
            [1032 + i as i32 % 2 * 110, 466 + i as i32 / 2 * 46, 104, 38],
            cmd,
            name,
            false,
        );
    }
    button(
        a,
        [1032, 605, 214, 43],
        "ok",
        if v.playing {
            "空格  暂停"
        } else {
            "空格  播放"
        },
        true,
    );
    button(a, [1032, 658, 214, 43], "fork", "从此处接管", false);
    button(a, [1032, 711, 214, 43], "back", "Esc  返回", false);
}
