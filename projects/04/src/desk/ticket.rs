use super::*;

const RED: u32 = 0xa13d38;
const RULE: u32 = 0xc7ae86;
const NOTES: [&str; 3] = [
    "本次没有其他已见目标在各项都不差、且至少一项更好。同分只列一条。",
    "每种行为组合选一条代表。即使成绩相同，不同机制也能分别入选。",
    "只说明这条路径上观察到的现象。需回头不等于无解；目标错过也可能只影响额外任务。",
];

pub(super) fn draw(a: &mut Art, v: &Desk, tab: usize, selected: usize) {
    paper(a);
    let Some(row) = v.rows.get(selected) else {
        blank(a, tab);
        return;
    };
    let id = format!("{}   /   {:03}", TABS[tab], selected + 1);
    a.bold(900, 238, 16, SEA, &id);
    seal(a, if tab == 2 { "核查" } else { "到达" });
    a.fit(900, 270, 235, 25, NIGHT, &row.title);
    lines(
        a,
        311,
        2,
        16,
        SEA,
        if row.tags.is_empty() {
            "未标记行为"
        } else {
            &row.tags
        },
    );
    dash(a, 365);
    for (i, x) in [921, 983, 1046, 1109, 1187].into_iter().enumerate() {
        a.center(x, 380, 14, SEA, AXES[i]);
        let val = table::value(i, row.metrics[i]);
        if a.width(&val, 20, 1) <= 58 {
            a.center(x, 405, 20, NIGHT, &val);
        } else {
            a.fit(x - 28, 407, 56, 16, NIGHT, &val);
        }
    }
    dash(a, 441);
    a.bold(
        900,
        456,
        17,
        RED,
        if tab == 2 {
            "证据说明"
        } else {
            "路线解读"
        },
    );
    lines(a, 485, 5, 17, NIGHT, &row.detail);
    lines(a, 607, 2, 15, SEA, NOTES[tab]);
    let (label, cmd) = if v.busy {
        ("搜索中…", "")
    } else if !row.playable {
        ("此条目不可播放", "")
    } else if tab == 2 {
        ("播放证据路径    Enter", "desk:play")
    } else {
        ("播放路线    Enter", "desk:play")
    };
    if tab != 2 && !v.busy {
        let pair = match v.pin {
            None => "设为 A",
            Some(key) if key == (tab, selected) => "取消 A",
            Some(_) => "与 A 对照",
        };
        button(a, [899, 658, 133, 46], pair, "desk:pair", false);
        button(
            a,
            [1041, 658, 186, 46],
            if row.playable {
                "播放路线  Enter"
            } else {
                label
            },
            cmd,
            true,
        )
    } else {
        button(a, [899, 658, 328, 46], label, cmd, true)
    }
}

fn blank(a: &mut Art, tab: usize) {
    a.bold(900, 240, 16, SEA, "阅读说明   /   GUIDE");
    seal(a, "夜邮");
    a.bold(900, 279, 24, NIGHT, "如何对照路线");
    for (i, note) in NOTES.iter().enumerate() {
        let y = 337 + i as i32 * 105;
        dash(a, y - 12);
        a.bold(900, y, 17, if tab == i { RED } else { SEA }, TABS[i]);
        if i == tab {
            a.gem(1214, y + 9, 6, RED);
        }
        lines(a, y + 30, 3, 16, NIGHT, note);
    }
    button(a, [899, 658, 328, 46], "请先选择条目", "", false);
}

fn paper(a: &mut Art) {
    a.rect([882, 211, 370, 525], 0x071424);
    a.rect([878, 207, 370, 525], PAPER);
    a.border([878, 207, 370, 525], RULE);
    for y in [214, 718] {
        for i in 0..16 {
            let c = if i % 2 == 0 { 0xe66958 } else { 0x418986 };
            for dy in 0..7 {
                a.rect([894 + i * 22 - dy, y + dy, 13, 1], c);
            }
        }
    }
}

fn dash(a: &mut Art, y: i32) {
    for i in 0..36 {
        a.rect([901 + i * 9, y, 5, 1], RULE);
    }
}

fn seal(a: &mut Art, s: &str) {
    let (x, y) = (1192, 264);
    for r in [33, 29] {
        for dx in -r..=r {
            let dy = ((r * r - dx * dx) as f32).sqrt().round() as i32;
            for d in [-dy, dy] {
                a.rect([x + dx, y + d, 2, 2], RED);
                a.rect([x + d, y + dx, 2, 2], RED);
            }
        }
    }
    for d in [-1, 1] {
        a.rect([x - 24, y + d * 12, 49, 1], RED);
        a.gem(x, y + d * 20, 3, RED);
    }
    a.center(x, y - 9, 17, RED, s);
}

// Bound authored line breaks as well as visual wrapping so playback stays accessible.
fn lines(a: &mut Art, y: i32, limit: usize, size: i32, c: u32, text: &str) {
    let mut row = 0;
    let mut line = String::new();
    let mut width = 0;
    for ch in text.chars() {
        let advance = a.width(ch.encode_utf8(&mut [0; 4]), size, 0);
        if ch == '\n' || width + advance > 326 {
            if row + 1 == limit {
                while !line.is_empty() && a.width(&line, size, 0) > 326 - size {
                    line.pop();
                }
                line.push('…');
                break;
            }
            a.text(900, y + row as i32 * (size + 6), size, c, &line);
            line.clear();
            row += 1;
            width = 0;
        }
        if ch != '\n' {
            line.push(ch);
            width += advance;
        }
    }
    a.text(900, y + row as i32 * (size + 6), size, c, &line);
}
