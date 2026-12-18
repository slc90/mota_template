//! The field guide, causal receipts and read-only timeline.
use super::*;

pub(super) fn help(a: &mut Art) {
    letter(a, [121, 52, 1038, 685]);
    a.bold(171, 97, 33, NIGHT, "第一晚值班？先认认路。");
    a.text(
        174,
        151,
        18,
        SEA,
        "不用抢时间。每次行动后世界才会变化，查看地图和手册不消耗回合。",
    );
    cancel(a, 977, 127, "须知", RED);
    stamp(a, 1039, 99, 8, LETTER);
    dash(a, 173, 195, 932, 0xc8a06d);
    let guide = [
        (
            31,
            "先找急件，再找邮箱",
            "点地图上的急件，走到旁边或同格后选「拾取」。带到邮箱旁就会自动派送。左边的任务单写着特别要求。",
        ),
        (
            37,
            "走一步，或者走到空地",
            "方向键或 WASD 每次走一格。鼠标选空地，再点右边移动动作，沿途仍逐格结算。空格原地等待一回合。",
        ),
        (
            38,
            "动作跟着选格变化",
            "点右栏动作，或按它前面的数字。Enter 执行第一项。门、守卫要靠近再看；想放下或投出物件，先选落点。",
        ),
        (
            40,
            "小心视线和动静",
            "红框中的眼睛表示守卫视野。留心左侧警报和负重。行动后按 L 查因果记录；想了解物件，按 X 翻手册。",
        ),
        (
            43,
            "可以走回头路",
            "按 U 撤销，T 打开时间机器。拖动进度条或逐步回看，从旧回合接管后再行动，原来的分支仍可查看。",
        ),
        (
            46,
            "回看与分享",
            "时间机器里可切换分支、变速播放、导出录像。把 .mtr 文件拖到窗口即可观看。Esc 返回或暂停，F1 打开帮助。",
        ),
    ];
    for (i, (icon, title, text)) in guide.into_iter().enumerate() {
        let x = 173 + (i % 2) as i32 * 483;
        let y = 218 + (i / 2) as i32 * 140;
        a.icon(icon, x, y, 36);
        a.bold(x + 48, y + 7, 20, SEA, title);
        lines(a, [x, y + 48, 441, 84], 16, NIGHT, text);
    }
    button(a, [429, 654, 422, 47], "back", "我知道了    Esc", true);
}

pub(super) fn reader(a: &mut Art, v: &Screen) {
    let book = v.page == Page::Book;
    let (icon, title, sub) = if book {
        (45, "随身手册", "值班参考")
    } else {
        (37, "因果记录", "按发生顺序查阅")
    };
    letter(a, [140, 47, 1000, 693]);
    stamp(a, 196, 87, icon, LETTER);
    a.bold(274, 88, 29, NIGHT, title);
    a.text(276, 126, 16, SEA, sub);
    a.right(
        1084,
        110,
        20,
        RED,
        &format!("第 {} / {} 页", v.part.max(1), v.parts.max(1)),
    );
    dash(a, 192, 167, 894, 0xc5a571);
    if v.detail.is_empty() {
        a.center(640, 368, 19, SEA, "还没有记录");
    }
    for (i, line) in v.detail.iter().take(10).enumerate() {
        let y = 186 + i as i32 * 44;
        if i % 2 == 0 {
            a.rect([192, y, 896, 43], 0xf6e5c6);
        }
        a.gem(215, y + 21, 4, if book { SEA } else { RED });
        a.fit(235, y + 11, 835, 19, NIGHT, line);
    }
    button(
        a,
        [192, 652, 235, 46],
        if v.part > 1 { "prev" } else { "" },
        "上一页",
        false,
    );
    button(a, [452, 652, 376, 46], "back", "返回    Esc", true);
    button(
        a,
        [853, 652, 235, 46],
        if v.part < v.parts { "next" } else { "" },
        "下一页",
        false,
    );
}

fn receipts(a: &mut Art, v: &Screen) {
    slab(a, [964, 74, 300, 608], DECK, RIM);
    caption(a, 980, 95, 154, "这一步的因果");
    button(a, [1144, 84, 108, 34], "log", "全部记录 L", false);
    if v.log.is_empty() {
        lines(
            a,
            [981, 150, 262, 92],
            17,
            CLOUD,
            "这一刻没有事件。试试下一步，或拖动下方进度条。",
        );
    }
    for (i, line) in v.log.iter().take(8).enumerate() {
        let y = 134 + i as i32 * 54;
        let last = i + 1 == v.log.len().min(8);
        a.gem(982, y + 9, 4, if last { HONEY } else { LAGOON });
        if !last {
            a.rect([982, y + 17, 1, 39], RIM);
        }
        lines(
            a,
            [995, y, 255, 42],
            15,
            if last { HONEY } else { LETTER },
            line,
        );
    }
    dash(a, 980, 574, 265, RIM);
    if let Some([x, y]) = v.aligned {
        let label = if v.branch == 1 { "A" } else { "B" };
        a.bold(
            982,
            587,
            16,
            HONEY,
            &format!("对照 {label}   ·   A 第{x}步  /  B 第{y}步"),
        );
        button(
            a,
            [981, 619, 263, 41],
            "align",
            "跳到另一条的对照点  Tab",
            false,
        );
        return;
    }
    a.bold(982, 591, 17, HONEY, "接管后可以改走别的路");
    lines(
        a,
        [982, 620, 264, 44],
        16,
        CLOUD,
        "旧分支会保留。只想看看？按 Esc 离开回放。",
    );
}

pub(super) fn replay(a: &mut Art, v: &Screen) {
    receipts(a, v);
    slab(a, [16, 695, 1248, 92], DECK, RIM);
    let [x, y, w, h] = SCRUB;
    let cy = y + h / 2;
    let offset =
        ((w - 1) as f64 * v.step.min(v.total) as f64 / v.total.max(1) as f64).round() as i32;
    a.rect([x, cy - 3, w, 6], RIM);
    a.rect([x, cy - 3, offset, 6], LAGOON);
    let n = v.total.clamp(1, 60) as i32;
    for i in 0..=n {
        let d = i * (w - 1) / n;
        a.rect(
            [x + d, cy - 5, 1, 10],
            if d <= offset { LETTER } else { CLOUD },
        );
    }
    let c = if inside(SCRUB, a.pointer) {
        LETTER
    } else {
        HONEY
    };
    a.gem(x + offset, cy, 12, NIGHT);
    a.gem(x + offset, cy, 10, c);
    a.gem(x + offset, cy, 3, RED);
    a.fit(
        37,
        749,
        140,
        17,
        LETTER,
        &format!("第 {} / {} 步", v.step, v.total),
    );
    let branch = v.branches > 1;
    button(
        a,
        [182, 739, 42, 37],
        if branch { "branch-" } else { "" },
        "<",
        false,
    );
    a.fit(
        235,
        749,
        114,
        16,
        LAGOON,
        &format!("分支 {} / {}", v.branch, v.branches),
    );
    button(
        a,
        [355, 739, 42, 37],
        if branch { "branch+" } else { "" },
        ">",
        false,
    );
    button(
        a,
        [414, 739, 83, 37],
        if v.step > 0 { "prev" } else { "" },
        "上一步",
        false,
    );
    button(
        a,
        [505, 739, 110, 37],
        "run",
        if v.playing {
            "暂停 空格"
        } else {
            "播放 空格"
        },
        true,
    );
    button(
        a,
        [623, 739, 83, 37],
        if v.step < v.total { "next" } else { "" },
        "下一步",
        false,
    );
    button(
        a,
        [714, 739, 70, 37],
        "speed",
        &format!("{}×", v.speed),
        false,
    );
    button(a, [805, 739, 140, 37], "take", "从这里接管", true);
    button(a, [954, 739, 139, 37], "export", "导出录像", false);
    button(a, [1102, 739, 141, 37], "back", "返回 Esc", false);
}
