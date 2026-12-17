use super::*;

pub(super) fn title(a: &mut Art, p: &Project, v: &View, tick: usize) {
    a.sky();
    for k in 0..34 {
        a.shade([12 * k, 0, 12, H], DEEP, (172 - k * 5) as u32);
    }
    a.rect([24, 65, 1, 597], EDGE);
    for i in 0..75 {
        let major = i % 5 == 0;
        a.rect(
            [24, 65 + i * 8, if major { 9 } else { 4 }, 1],
            if major { BRASS } else { EDGE },
        );
    }
    let mut n = 70;
    while n > 19 && a.width(&p.title, n, 2) > 276 {
        n -= 1;
    }
    let y = 242 - n * 3 / 4;
    a.fit(50, y - 40, 261, 17, LIGHT, &p.en);
    if a.width(&p.title, n, 2) <= 276 {
        a.label(47, y + 4, n, DEEP, 2, &p.title);
        a.label(45, y, n, WHITE, 2, &p.title);
    } else {
        a.fit(45, y, 276, n, WHITE, &p.title);
    }
    a.rect([0, 240, 406, 2], CUT);
    a.gem(24, 241, 5, CUT);
    a.gem(24, 241, 2, WHITE);
    paragraph(a, [51, 284, 253, 67], 17, PAPER, &p.subtitle);
    for (i, text) in v.options.iter().enumerate() {
        let t = 377 + i as i32 * 58;
        let b = [45, t, 252, 46];
        let active = i == v.cursor;
        a.shade(b, if active { SLATE } else { DEEP }, 189);
        if active {
            a.rect([45, t + 45, 252, 1], BRASS);
            a.rect([45, t, 3, 46], SUN);
            let pulse = ((tick % 24) as i32 - 12).unsigned_abs() * 20;
            a.gem(24, t + 23, 7, blend(BRASS, WHITE, pulse));
            a.gem(24, t + 23, 3, SLATE);
            a.gem(275, t + 23, 4, SUN);
        }
        a.text(
            62,
            t + 14,
            15,
            if active { LIGHT } else { DIM },
            &format!("{:02}", i + 1),
        );
        a.fit(101, t + 10, 160, 22, if active { SUN } else { WHITE }, text);
        a.action(b, (i + 1).to_string());
    }
    a.fit(
        47,
        706,
        265,
        15,
        PAPER,
        "方向键选择    回车确认    数字直达",
    );
    a.fit(
        47,
        741,
        265,
        15,
        DIM,
        &format!(
            "v{}     M  {}",
            p.version,
            if v.muted { "开启声音" } else { "静音" }
        ),
    );
    a.action([79, 734, 118, 36], "mute");
}

pub(super) fn list(a: &mut Art, p: &Project, r: &Run, v: &View) {
    let count = v.options.len() as i32;
    let start = v.cursor / 8 * 8;
    let h = count.min(8) * 53 + 194;
    let top = (H - h) / 2;
    let title = match v.page {
        Page::Confirm => "请确认",
        Page::Fly => "选择目的地",
        _ => "暂停",
    };
    frame(a, [392, top, 496, h]);
    heading(a, 422, top + 29, 320, title);
    button(a, [765, top + 22, 94, 36], "back", "Esc 返回", false);
    let info = match v.page {
        Page::Confirm => "重新开始会覆盖自动存档，手动存档不受影响。",
        Page::Fly if count == 0 => "尚未到过其他楼层，暂时没有可选目的地。",
        _ => p.maps[r.floor].name.as_str(),
    };
    a.fit(422, top + 73, 436, 17, DIM, info);
    for (i, s) in v.options.iter().enumerate().skip(start).take(8) {
        row(
            a,
            [422, top + 111 + (i - start) as i32 * 53, 436, 46],
            i,
            v.cursor,
            s,
            None,
        );
    }
    let t = top + h - 60;
    if v.page == Page::Fly && count > 8 {
        button(a, [422, t, 122, 38], "left", "← 上一页", false);
        a.center(
            640,
            t + 10,
            17,
            DIM,
            &format!("{} / {}", start / 8 + 1, v.options.len().div_ceil(8)),
        );
        button(a, [736, t, 122, 38], "right", "下一页 →", false);
    } else if v.page == Page::Pause {
        button(a, [422, t, 138, 38], "record", "P   导出", false);
        button(a, [570, t, 138, 38], "help", "H   帮助", false);
        button(
            a,
            [718, t, 140, 38],
            "mute",
            if v.muted {
                "M   取消静音"
            } else {
                "M   静音"
            },
            v.muted,
        );
    } else {
        a.center(640, t + 10, 16, DIM, "方向键选择   ·   空格 / 回车确认");
    }
}

pub(super) fn talk(a: &mut Art, p: &Project, r: &Run, v: &View) {
    let Some(scene) = r.scene.as_ref().and_then(|key| p.scenes.get(key)) else {
        return;
    };
    let top = 564 - 49 * v.options.len() as i32;
    let portrait = scene.speaker == p.label(13);
    let x = if portrait { 396 } else { 157 };
    frame(a, [121, top, 1038, 738 - top]);
    if portrait {
        a.portrait(134, 448);
        a.rect([374, top + 24, 1, 686 - top], EDGE);
    }
    a.fit(x, top + 23, 500, 22, SUN, &scene.speaker);
    a.right(
        1122,
        top + 29,
        15,
        DIM,
        &format!("{:02}  /  {:02}", v.line + 1, scene.lines.len()),
    );
    if let Some(line) = scene.lines.get(v.line) {
        paragraph(a, [x, top + 69, 1120 - x, 86], 22, WHITE, line);
    }
    if v.options.len() == 1 {
        a.action([121, top, 1038, 738 - top], "1");
    }
    for (i, s) in v.options.iter().enumerate() {
        row(
            a,
            [x, top + 160 + i as i32 * 49, 1120 - x, 42],
            i,
            v.cursor,
            s,
            None,
        );
    }
}

pub(super) fn ending(a: &mut Art, p: &Project, r: &Run, v: &View) {
    a.sky();
    a.shade([0, 0, W, H], DEEP, 101);
    frame(a, [65, 73, 703, 654]);
    a.fit(110, 115, 610, 21, LIGHT, &p.title);
    if let Some(scene) = r.end.as_ref().and_then(|key| p.scenes.get(key)) {
        a.fit(110, 166, 610, 40, WHITE, &scene.speaker);
        a.rect([0, 240, 718, 2], CUT);
        a.gem(719, 241, 4, SUN);
        paragraph(a, [110, 270, 610, 330], 21, PAPER, &scene.lines.join("\n"));
    }
    a.rect([110, 624, 610, 1], EDGE);
    a.fit(
        110,
        655,
        610,
        18,
        LIGHT,
        &format!(
            "{} 步   /   {} 战   /   剩余生命 {}     {}",
            r.steps, r.fights, r.hero.hp, r.badge
        ),
    );
    for (i, s) in v.options.iter().enumerate() {
        row(a, [826, 545 + i as i32 * 64, 374, 54], i, v.cursor, s, None);
    }
}

pub(super) fn help(a: &mut Art, p: &Project) {
    frame(a, [128, 64, 1024, 672]);
    heading(a, 172, 104, 774, "操作指南");
    button(a, [985, 94, 120, 40], "back", "Esc 返回", false);
    let rows = [
        ("方向键 / 点击", "移动、交互或选择选项"),
        ("回车 / 空格", "确认，数字键直接选择"),
        ("Esc / H", "返回或暂停 / 帮助"),
        ("X / G / B", "手册 / 飞行 / 背包"),
        ("L / V", "显示损血 / 攻击临界"),
        ("U / Y", "撤销 / 重做"),
        ("T / P", "时间回放 / 导出记录"),
        ("F5 / F9 / M", "存档 / 读档 / 静音"),
    ];
    for (i, (key, desc)) in rows.into_iter().enumerate() {
        let x = 172 + (i as i32 % 2) * 486;
        let y = 164 + (i as i32 / 2) * 49;
        a.fit(x, y, 149, 17, SUN, key);
        a.fit(x + 158, y, 288, 17, PAPER, desc);
    }
    heading(a, 172, 382, 934, "规则");
    let rules = [
        "移动到相邻目标即可交互。点击远处目标自动寻路，途中不会主动触发其他事件。",
        "损血达到生命值时不能战斗。蓝色 + 数字为缩短回合或破防所需的额外攻击。",
        "每胜一战获得 1 能量；备好的技能在下次胜利时消耗 3 能量。每 6 经验自动升级。",
    ];
    for (i, line) in rules
        .into_iter()
        .chain(p.help.iter().take(5).map(String::as_str))
        .enumerate()
    {
        let y = 429 + i as i32 * 35;
        a.gem(178, y + 9, 3, if i < 3 { BRASS } else { GLASS });
        a.fit(197, y, 907, 17, if i < 3 { PAPER } else { LIGHT }, line);
    }
}
