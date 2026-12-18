//! Floor plan, with live sightlines and stacked tokens on the same square.
use super::*;

fn corners(a: &mut Art, [x, y, w, h]: Box4, c: u32) {
    for (u, dx) in [(x, 1), (x + w - 1, -1)] {
        for (v, dy) in [(y, 1), (y + h - 1, -1)] {
            for t in 0..3 {
                a.rect([u.min(u + dx * 12), v + dy * t, 13, 1], c);
                a.rect([u + dx * t, v.min(v + dy * 12), 1, 13], c);
            }
        }
    }
}

fn stack(a: &mut Art, [x, y, s, _]: Box4, icons: &[usize], tick: usize) {
    let Some((&top, under)) = icons.split_last() else {
        return;
    };
    let lift = if (8..=14).contains(&top) {
        (tick / 5 % 2) as i32 * 2
    } else {
        0
    };
    if under.is_empty() {
        a.icon(top, x, y - lift, s);
        return;
    }
    // On a shared tile the foreground actor keeps its silhouette. The lower
    // tokens remain legible as a little inventory along the bottom edge.
    let side = s * 3 / 4;
    a.icon(top, x + (s - side) / 2, y - lift, side);
    let n = s / 3;
    let count = under.len().min(3) as i32;
    let left = x + (s - n * count) / 2;
    a.rect([left, y + s - n, n * count, n], NIGHT);
    for (i, &id) in under.iter().take(3).enumerate() {
        let u = left + i as i32 * n;
        if i == 2 && under.len() > 3 {
            a.center(
                u + n / 2,
                y + s - n + 2,
                13,
                HONEY,
                &format!("+{}", under.len() - 2),
            );
        } else {
            a.icon(id, u, y + s - n, n);
        }
    }
}

fn marker(a: &mut Art, x: i32, y: i32, tick: usize) {
    let top = y + ((tick / 2 % 8) as i32 - 4).abs();
    for i in 0..6 {
        let r = 6 - i;
        a.rect([x - r - 2, top + i, 2 * r + 5, 5], NIGHT);
    }
    for i in 0..6 {
        a.rect([x - 6 + i, top + i + 1, 13 - 2 * i, 2], LAGOON);
    }
}

pub(super) fn board(a: &mut Art, v: &Screen, tick: usize) {
    slab(a, [260, 74, 692, 608], DECK, RIM);
    if v.w == 0 || v.h == 0 {
        return;
    }
    let w = v.w as i32;
    let h = v.h as i32;
    let s = (682 / w).min(558 / h).min(76);
    let left = 606 - w * s / 2;
    let top = 359 - h * s / 2;
    let mut focus = None;
    // Dark mat around smaller floors.
    for y in (88..636).step_by(18) {
        for x in (276..946).step_by(18) {
            a.rect([x, y, 2, 2], TILE);
        }
    }
    a.rect([left - 3, top - 3, w * s + 6, h * s + 6], NIGHT);
    let position = |i: usize| {
        [
            left + (i % v.w) as i32 * s,
            top + (i / v.w) as i32 * s,
            s,
            s,
        ]
    };
    for (i, cell) in v.cells.iter().enumerate() {
        let b = position(i);
        let [x, y, ..] = b;
        a.icon(cell.ground, x, y, s);
        a.rect([x, y, s, 1], NIGHT);
        a.rect([x, y, 1, s], NIGHT);
        if cell.seen {
            a.shade(b, 0xff573e, 61);
            a.border([x + 1, y + 1, s - 2, s - 2], 0xe17e63);
        }
        if i == v.player {
            a.shade(b, LAGOON, 68);
        }
        if i == v.selected && v.page == Page::Play {
            a.shade(b, HONEY, 42);
        }
    }
    for (i, cell) in v.cells.iter().enumerate() {
        let b = position(i);
        let [x, y, ..] = b;
        stack(a, b, &cell.icons, tick);
        if cell.seen {
            a.rect([x + 2, y + 2, 18, 14], RED);
            a.icon(40, x + 2, y, 18);
        }
        if inside(b, a.pointer) {
            focus = Some(i);
        }
        if v.page == Page::Play {
            a.action(b, format!("cell:{i}"));
        }
    }
    if v.player < v.cells.len() {
        let [x, y, ..] = position(v.player);
        a.border([x + 4, y + 4, s - 8, s - 8], LAGOON);
        marker(a, x + s / 2, y - 4, tick);
    }
    if v.page == Page::Play && v.selected < v.cells.len() {
        let b = position(v.selected);
        a.border(b, HONEY);
        corners(a, b, 0xffe793);
    }
    if let Some(i) = focus {
        let b = position(i);
        if i != v.selected || v.page == Page::Time {
            corners(a, b, LETTER);
        }
        if !v.notice.is_empty() {
            return;
        }
        a.icon(45, 275, 647, 28);
        let name = &v.cells[i].name;
        let sight = if v.cells[i].seen {
            "    /    守卫视野"
        } else {
            ""
        };
        a.fit(312, 652, 620, 17, LETTER, &format!("{name}{sight}"));
    } else if v.notice.is_empty() {
        marker(a, 292, 655, tick);
        a.text(310, 653, 16, LAGOON, "你的位置");
        a.icon(40, 420, 647, 28);
        a.text(453, 653, 16, SALMON, "守卫视野");
        if v.page == Page::Play {
            corners(a, [567, 652, 22, 20], HONEY);
            a.text(600, 653, 16, HONEY, "已选格");
            a.right(931, 653, 16, CLOUD, "悬停查看 · 点击选格");
        } else {
            a.right(931, 653, 16, HONEY, "回放中 · 拖动下方时间轴");
        }
    }
}
