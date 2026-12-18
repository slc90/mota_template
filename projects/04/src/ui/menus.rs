//! The dispatch counter and the receipt after a run.
use super::*;

pub(super) fn title(a: &mut Art, v: &Screen, tick: usize) {
    a.sky();
    // Keep the entire clock tower and the courier on the right unobstructed.
    for (i, (x, y)) in [(525, 108), (575, 374), (610, 249), (692, 125), (556, 590)]
        .into_iter()
        .enumerate()
    {
        let r = ((tick / 2 + i * 5) % 18) as i32;
        let d = (r - 9).abs() / 2 + 1;
        a.gem(x, y, d / 2, HONEY);
        a.rect([x - d, y, 2 * d + 1, 1], LETTER);
        a.rect([x, y - d, 1, 2 * d + 1], LETTER);
    }
    envelope(a, 54, 43);
    a.bold(101, 43, 19, LAGOON, "N I G H T    M A I L");
    a.bold(55, 85, 68, 0x893f45, "夜班快递");
    a.bold(52, 80, 68, LETTER, "夜班快递");
    cancel(a, 444, 113, "夜班", HONEY);
    letter(a, [46, 180, 444, 434]);
    a.bold(69, 205, 22, SEA, "选择一张派送单");
    a.right(466, 209, 16, RED, "回合制冒险");
    for (i, name) in v.names.iter().take(3).enumerate() {
        let y = 244 + i as i32 * 67;
        let b = [66, y, 404, 62];
        let on = v.scene == i;
        let hot = inside(b, a.pointer);
        let bg = if on {
            SEA
        } else if hot {
            0xffd392
        } else {
            0xf4dfba
        };
        a.rect(b, bg);
        if hot {
            a.border(b, RED);
        }
        stamp(a, 71, y + 3, [34, 10, 31][i], bg);
        let c = if on { LETTER } else { NIGHT };
        a.bold(
            143,
            y + 20,
            18,
            if on { LAGOON } else { RED },
            &format!("0{}", i + 1),
        );
        a.fit(185, y + 19, 248, 20, c, name);
        if on {
            a.gem(449, y + 31, 8, HONEY);
            a.gem(449, y + 31, 3, RED);
        }
        a.action(b, format!("scene:{i}"));
    }
    dash(a, 69, 457, 398, 0xc5a571);
    lines(a, [71, 468, 396, 63], 17, NIGHT, &v.intro);
    button(a, [68, 545, 394, 45], "new", "开始派送    Enter", true);
    for (x, w, cmd, text) in [
        (
            46,
            173,
            if v.can_resume { "resume" } else { "" },
            if v.can_resume {
                "继续上次派送"
            } else {
                "暂无存档"
            },
        ),
        (230, 146, "help", "玩法说明 F1"),
        (387, 103, "quit", "退出"),
    ] {
        button(a, [x, 632, w, 45], cmd, text, false);
    }
    slab(a, [46, 693, 444, 45], NIGHT, RIM);
    a.icon(46, 60, 700, 30);
    a.text(
        103,
        706,
        16,
        CLOUD,
        "导入录像   /   把 .mtr 文件拖进游戏窗口",
    );
}

pub(super) fn pause(a: &mut Art, v: &Screen) {
    letter(a, [385, 122, 510, 546]);
    a.bold(427, 177, 32, DECK, "暂停派送");
    cancel(a, 817, 191, "暂存", RED);
    a.fit(
        430,
        242,
        416,
        20,
        SEA,
        &format!("{:02}F   {}    /    第 {} 回合", v.floor, v.title, v.turn),
    );
    dash(a, 430, 279, 420, 0xc5a571);
    lines(a, [430, 301, 420, 86], 18, NIGHT, &v.intro);
    for (i, (cmd, s)) in [
        ("resume", "继续派送"),
        ("title", "保存并返回标题"),
        ("quit", "退出游戏"),
    ]
    .into_iter()
    .enumerate()
    {
        button(a, [430, 412 + i as i32 * 67, 420, 49], cmd, s, i == 0);
    }
}

pub(super) fn end(a: &mut Art, v: &Screen) {
    letter(a, [167, 87, 946, 626]);
    a.bold(218, 147, 36, NIGHT, "夜班回执");
    a.fit(
        219,
        206,
        502,
        20,
        SEA,
        &format!("{}   /   共 {} 回合", v.title, v.turn),
    );
    dash(a, 218, 254, 844, 0xc3a27d);
    cancel(a, 932, 180, "结算", RED);
    stamp(a, 994, 152, 31, LETTER);
    lines(a, [220, 290, 536, 143], 20, NIGHT, &v.ending);
    a.portrait(789, 276);
    for (i, s) in v.medals.iter().take(4).enumerate() {
        let x = 219 + i as i32 % 2 * 274;
        let y = 446 + i as i32 / 2 * 55;
        a.rect([x, y, 260, 47], 0xf4dfba);
        a.icon(47, x + 7, y + 5, 36);
        a.fit(x + 54, y + 13, 194, 18, SEA, s);
    }
    dash(a, 218, 576, 844, 0xc3a27d);
    button(
        a,
        [218, 608, 408, 52],
        "time",
        "时间机器   /   回看与接管",
        true,
    );
    button(a, [650, 608, 410, 52], "title", "返回标题", false);
}
