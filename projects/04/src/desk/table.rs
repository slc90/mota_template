use super::*;

pub(super) fn value(i: usize, n: i64) -> String {
    match (i, n) {
        (3 | 4, 0) => "否".into(),
        (3 | 4, 1) => "是".into(),
        _ => n.to_string(),
    }
}

pub(super) fn list(a: &mut Art, v: &Desk, tab: usize, selected: usize) {
    let first = selected / PAGE * PAGE;
    let total = v.rows.len();
    let pages = total.div_ceil(PAGE);
    let sheet = &v.rows[first..(first + PAGE).min(total)];
    a.rect([32, 207, 828, 525], DECK);
    a.border([32, 207, 828, 525], RIM);
    for (i, name) in TABS.iter().enumerate() {
        let x = 32 + i as i32 * 276;
        let b = [x, 207, 276, 50];
        let on = i == tab;
        let hot = inside(b, a.pointer);
        let accent = if i == 2 { CORAL } else { MINT };
        let bg = if on {
            SEA
        } else if hot {
            TILE
        } else {
            DECK
        };
        a.rect(b, bg);
        a.border(b, if hot { GOLD } else { RIM });
        if on {
            a.rect([x, 254, 276, 3], accent);
        }
        a.bold(x + 24, 221, 19, if on { PAPER } else { CLOUD }, name);
        a.right(x + 253, 222, 18, accent, &v.counts[i].to_string());
        a.action(b, format!("desk:tab:{i}"));
    }
    a.text(51, 272, 15, CLOUD, "编号");
    a.text(
        99,
        272,
        15,
        CLOUD,
        if tab == 2 {
            "证据类型"
        } else {
            "路线名称"
        },
    );
    for (i, x) in CENTERS.into_iter().enumerate() {
        a.center(x, 272, 15, CLOUD, AXES[i]);
    }
    a.text(631, 272, 15, CLOUD, "行为标签");
    a.rect([44, 300, 804, 1], RIM);
    if sheet.is_empty() {
        empty(a, v, tab);
    } else {
        for (i, row) in sheet.iter().enumerate() {
            let index = first + i;
            let y = 305 + i as i32 * 44;
            let b = [43, y, 806, 42];
            let hot = inside(b, a.pointer);
            let on = index == selected;
            let bg = if on {
                SEA
            } else if hot {
                TILE
            } else if i % 2 == 0 {
                0x12283a
            } else {
                DECK
            };
            let fg = if on { PAPER } else { CLOUD };
            a.rect(b, bg);
            if on {
                a.rect([43, y, 4, 42], GOLD);
            }
            if hot {
                a.border(b, GOLD);
            }
            a.fit(
                54,
                y + 13,
                41,
                15,
                if on { GOLD } else { MINT },
                &format!("{:02}", index + 1),
            );
            a.fit(
                99,
                y + 12,
                118,
                17,
                if tab == 2 && !on { CORAL } else { PAPER },
                &row.title,
            );
            for (j, x) in CENTERS.into_iter().enumerate() {
                let n = row.metrics[j];
                let standout = tab != 2
                    && sheet.iter().any(|r| r.metrics[j] != n)
                    && sheet.iter().all(|r| {
                        if j == 0 {
                            n <= r.metrics[j]
                        } else {
                            n >= r.metrics[j]
                        }
                    });
                let color = if standout { GOLD } else { fg };
                let s = value(j, n);
                if a.width(&s, 17, 1) > 60 {
                    a.fit(x - 30, y + 13, 60, 15, color, &s);
                } else {
                    a.center(x, y + 12, 17, color, &s);
                }
            }
            if v.pin == Some((tab, index)) {
                a.bold(75, y + 12, 17, GOLD, "A");
            }
            a.fit(631, y + 13, 208, 16, fg, &row.tags);
            a.action(b, format!("desk:row:{index}"));
        }
    }
    a.rect([44, 665, 804, 1], RIM);
    let hint = if tab == 2 {
        "数值为证据节点的记录，不是通关成绩"
    } else {
        "金色为本页较优值：步数越少越好，其余越高越好"
    };
    a.fit(51, 689, 442, 15, if tab == 2 { CORAL } else { GOLD }, hint);
    let prev = if first > 0 {
        format!("desk:row:{}", first - PAGE)
    } else {
        String::new()
    };
    let next = if first + PAGE < total {
        format!("desk:row:{}", first + PAGE)
    } else {
        String::new()
    };
    button(a, [514, 679, 99, 39], "上一页", &prev, false);
    let page = if pages == 0 { 0 } else { first / PAGE + 1 };
    a.center(680, 690, 16, CLOUD, &format!("{page}  /  {pages}"));
    button(a, [746, 679, 99, 39], "下一页", &next, false);
}

fn empty(a: &mut Art, v: &Desk, tab: usize) {
    let (title, hint) = if v.busy {
        ("正在整理路线", "搜索完成后，这里会列出可供对照的条目。")
    } else if v.stop.is_empty() {
        ("等待一份派送单", "选好场景和预算，点击「开始搜索」。")
    } else if tab == 2 {
        ("暂无证据样本", "没有收录样本，不代表所有状态都安全。")
    } else {
        (
            "本次未收录目标路线",
            "可以调整预算重新搜索，或查看可疑证据。",
        )
    };
    for j in 0..4 {
        let x = 336 + j * 72;
        if j != 3 {
            for i in 0..7 {
                a.rect([x + 9 + i * 9, 416, 5, 1], RIM);
            }
        }
        a.gem(x, 416, 9, SEA);
        a.gem(x, 416, 4, if j == 3 { GOLD } else { MINT });
    }
    a.center(446, 458, 24, PAPER, title);
    a.center(446, 504, 16, CLOUD, hint);
}
