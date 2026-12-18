//! Manifest at left, contextual actions at right. No call here simulates a turn.
use super::*;

pub(super) fn header(a: &mut Art, v: &Screen) {
    a.rect([0, 0, W, 62], DECK);
    a.rect([0, 61, W, 1], RIM);
    envelope(a, 23, 20);
    a.bold(69, 18, 23, LETTER, "夜班快递");
    a.right(235, 20, 20, HONEY, &format!("{:02}F", v.floor));
    a.rect([248, 15, 1, 32], RIM);
    a.fit(269, 19, 218, 21, LAGOON, &v.title);
    a.icon(43, 499, 14, 32);
    a.fit(538, 21, 115, 17, LETTER, &format!("第 {} 回合", v.turn));
    if v.page == Page::Time {
        a.right(
            1247,
            19,
            19,
            HONEY,
            "时间机器    /    预览不会改动原来的路线",
        );
    } else {
        for (i, (cmd, text)) in [
            ("undo", "撤销 U"),
            ("time", "时间机器 T"),
            ("book", "手册 X"),
            ("log", "因果 L"),
            ("help", "帮助 F1"),
            ("pause", "暂停 Esc"),
        ]
        .into_iter()
        .enumerate()
        {
            button(a, [657 + i as i32 * 102, 12, 96, 37], cmd, text, false);
        }
    }
}

pub(super) fn manifest(a: &mut Art, v: &Screen) {
    letter(a, [16, 74, 232, 235]);
    a.bold(31, 98, 20, RED, "派送任务");
    a.right(231, 102, 14, SEA, "NIGHT MAIL");
    lines(a, [31, 130, 202, 62], 16, NIGHT, &v.goal);
    dash(a, 31, 200, 201, 0xc69e71);
    a.bold(31, 210, 16, SEA, "额外委托");
    lines(
        a,
        [31, 234, 202, 58],
        15,
        DECK,
        if v.optional.is_empty() {
            "无"
        } else {
            &v.optional
        },
    );

    slab(a, [16, 319, 232, 99], DECK, RIM);
    a.icon(41, 29, 329, 34);
    a.fit(67, 335, 65, 19, LETTER, &v.hp.to_string());
    a.icon(42, 135, 329, 34);
    a.fit(174, 335, 65, 19, HONEY, &v.gold.to_string());
    let (bg, fg, s) = if v.alarm {
        (0x623846, SALMON, "警铃已响")
    } else {
        (SEA, LAGOON, "未触发警报")
    };
    a.rect([27, 371, 210, 36], bg);
    a.icon(if v.alarm { 35 } else { 36 }, 46, 373, 32);
    a.center(146, 380, 17, fg, s);

    slab(a, [16, 428, 232, 254], DECK, RIM);
    caption(a, 30, 444, 94, "邮包");
    a.icon(44, 127, 439, 28);
    let full = v.weight >= v.capacity;
    a.right(
        232,
        445,
        16,
        if full { HONEY } else { CLOUD },
        &format!("{} / {}", v.weight, v.capacity),
    );
    for i in 0..6 {
        let y = 475 + i * 33;
        a.rect([28, y, 208, 30], if i % 2 == 0 { TILE } else { DECK });
        if let Some((icon, s)) = v.bag.get(i as usize) {
            a.icon(*icon, 33, y, 30);
            a.fit(
                71,
                y + 6,
                156,
                16,
                if *icon == 31 { HONEY } else { LETTER },
                s,
            );
        } else {
            a.text(39, y + 7, 14, 0x71969e, &format!("0{}", i + 1));
            dash(a, 72, y + 15, 145, RIM);
        }
    }
}

pub(super) fn order(a: &mut Art, v: &Screen) {
    slab(a, [964, 74, 300, 412], DECK, RIM);
    a.icon(45, 975, 85, 32);
    let title = v.inspect.first().map_or("选择地图上的格子", String::as_str);
    a.fit(1014, 91, 237, 19, HONEY, title);
    for (i, line) in v.inspect.iter().skip(1).take(3).enumerate() {
        a.fit(980, 126 + i as i32 * 22, 269, 17, CLOUD, line);
    }
    dash(a, 979, 196, 270, RIM);
    a.text(980, 205, 15, LAGOON, "可执行动作");
    a.right(1248, 205, 14, CLOUD, "点击 / 数字键");
    if v.actions.is_empty() {
        lines(
            a,
            [983, 256, 260, 148],
            17,
            LETTER,
            "这里暂时没有动作。\n试试选择空地，或走到物件旁再选中它。",
        );
    }
    for (i, text) in v.actions.iter().take(6).enumerate() {
        let y = 231 + i as i32 * 42;
        let b = [977, y, 274, 36];
        let hot = inside(b, a.pointer);
        let (fill, fg) = if hot {
            (HONEY, NIGHT)
        } else if i == 0 {
            (LAGOON, NIGHT)
        } else {
            (TILE, LETTER)
        };
        slab(a, b, fill, if hot { LETTER } else { RIM });
        a.rect([984, y + 6, 24, 24], NIGHT);
        let cmd = (i + 1).to_string();
        a.center(996, y + 9, 16, if hot { HONEY } else { LAGOON }, &cmd);
        a.fit(1016, y + 9, 228, 16, fg, text);
        a.action(b, cmd);
    }
    slab(a, [964, 496, 300, 186], DECK, RIM);
    caption(a, 979, 513, 155, "最近因果");
    button(a, [1144, 504, 108, 34], "log", "全部记录 L", false);
    if v.log.is_empty() {
        lines(
            a,
            [980, 562, 264, 96],
            16,
            CLOUD,
            "行动之后，这里会记录发生了什么。点「全部记录」追查原因。",
        );
    }
    let start = v.log.len().saturating_sub(3);
    for (i, s) in v.log[start..].iter().enumerate() {
        let y = 549 + i as i32 * 43;
        let c = if i + start + 1 == v.log.len() {
            HONEY
        } else {
            CLOUD
        };
        lines(a, [978, y, 272, 37], 15, c, s);
    }
}

pub(super) fn footer(a: &mut Art, v: &Screen) {
    slab(a, [16, 695, 562, 90], DECK, RIM);
    a.icon(13, 26, 708, 62);
    a.bold(98, 705, 16, HONEY, "本层提示");
    lines(a, [98, 730, 462, 46], 17, LETTER, &v.hint);
    slab(a, [590, 695, 674, 90], DECK, RIM);
    a.bold(
        609,
        711,
        17,
        LAGOON,
        "点地图选格，再点右侧动作。选空地可以自动走过去。",
    );
    a.fit(
        609,
        749,
        501,
        16,
        CLOUD,
        "方向键 / WASD 走一格     Enter 执行第一项     空格等待",
    );
    button(a, [1122, 717, 124, 44], "wait", "等待一回合", false);
}
