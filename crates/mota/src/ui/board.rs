use super::*;

pub(super) fn play(a: &mut Art, p: &Project, r: &Run, v: &View, tick: usize) {
    let m = &p.maps[r.floor];
    let g = m.grid;
    let room = r.room();
    let n = (H - Y * 2) / g.0.max(g.1) as i32;
    let (w, h) = (g.0 as i32 * n, g.1 as i32 * n);
    let (x, y) = ((W - w) / 2, (H - h) / 2);
    let cell = |i: usize| {
        let (u, v) = g.xy(i);
        [x + n * u as i32, y + n * v as i32, n, n]
    };
    let hover = (0..g.area()).find(|&i| inside(cell(i), a.pointer));
    backdrop(a, tick);
    frame(a, [x - 7, y - 7, w + 14, h + 14]);
    a.border([x - 2, y - 2, w + 4, h + 4], GLASS);
    a.fit(
        X,
        10,
        478,
        21,
        PAPER,
        &format!("{:02}   /   {}", r.floor + 1, m.name),
    );
    a.right(
        W - X,
        13,
        16,
        DIM,
        &format!(
            "{} 步    ·    {} 战    /    {}",
            r.steps,
            r.fights,
            g.name(r.pos)
        ),
    );
    for col in 0..g.0 {
        let color = if hover.is_some_and(|i| g.xy(i).0 == col) {
            SUN
        } else {
            DIM
        };
        let u = x + n * col as i32 + n / 2;
        a.rect([u, y + h + 3, 1, 5], color);
        a.center(
            u,
            y + h + 13,
            15,
            color,
            &char::from(b'A' + col as u8).to_string(),
        );
    }
    for line in 0..g.1 {
        let color = if hover.is_some_and(|i| g.xy(i).1 == line) {
            SUN
        } else {
            DIM
        };
        let top = y + line as i32 * n + n / 2;
        a.rect([x - 8, top, 5, 1], color);
        a.center(x - 20, top - 8, 14, color, &(line + 1).to_string());
    }
    for (i, &id) in room.ground.iter().enumerate() {
        let [u, t, ..] = cell(i);
        a.icon(id as usize, u, t, n);
        a.action(cell(i), g.name(i));
    }
    for (i, &id) in room.objects.iter().enumerate() {
        let [u, t, ..] = cell(i);
        if id != 0 {
            a.actor(id as usize, u, t, n);
        }
        if let Some(e) = p.enemy(id).filter(|_| v.loss || v.critical) {
            let f = forecast(&r.hero, e);
            if v.loss {
                let s = f.loss.map_or_else(|| "×".into(), |d| d.to_string());
                tag(a, u + n / 2, t + n - 18, n, preview::risk(&f), &s);
            }
            if v.critical && (f.critical.is_some() || f.need > 0) {
                let s = format!("+{}", f.critical.unwrap_or(f.need));
                tag(a, u + n / 2, t, n, BLUE, &s);
            }
        }
    }
    let [mut u, mut t, ..] = cell(r.pos);
    if let Some(fx) = v.pose {
        let [x0, y0, ..] = cell(fx.from);
        let [x1, y1, ..] = cell(fx.to);
        let f = fx.blend;
        u = x0 + ((x1 - x0) as f32 * f).round() as i32;
        t = y0 + ((y1 - y0) as f32 * f - 4. * (f * std::f32::consts::PI).sin()).round() as i32;
    }
    let glow = blend(BRASS, SUN, ((tick % 20) as i32 - 10).unsigned_abs() * 25);
    a.shade([u, t, n, n], SUN, 37);
    a.actor(15, u, t, n);
    corners(a, [u, t, n, n], glow);
    a.gem(u + n / 2, t + 3, 4, WHITE);
    a.gem(u + n / 2, t + 3, 2, BRASS);
    if let Some(fx) = v.pose.filter(|fx| fx.burst >= 0.) {
        let f = fx.burst;
        let cx = u + n / 2;
        let cy = t + n / 2;
        let col = if fx.travel {
            LIGHT
        } else if v.cue == "hit" {
            ROSE
        } else if fx.hp > 0 {
            MINT
        } else {
            SUN
        };
        for k in 0..10 {
            let angle = k as f32 * 0.6283 + f * 0.5;
            let radius = n as f32 * (0.25 + 0.55 * f);
            a.gem(
                cx + (angle.cos() * radius) as i32,
                cy + (angle.sin() * radius) as i32,
                (4. * (1. - f)).ceil() as i32,
                col,
            );
        }
        if fx.hp != 0 {
            let top = (t - 18 - (f * 24.) as i32).max(4);
            let s = format!("{:+}", fx.hp);
            a.center(cx + 1, top + 2, 20, DEEP, &s);
            a.center(cx, top, 20, if fx.hp < 0 { ROSE } else { MINT }, &s);
        }
    }
    if let Some(i) = hover.filter(|_| matches!(v.page, Page::Play | Page::Time)) {
        let path = r.path(p, i);
        if let Some(path) = &path {
            for &j in path {
                if j != i && j != r.pos {
                    let [px, py, ..] = cell(j);
                    a.gem(px + n / 2, py + n / 2, 4, BASE);
                    a.gem(px + n / 2, py + n / 2, 2, LIGHT);
                }
            }
        }
        let color = if path.is_some() || r.pos == i {
            LIGHT
        } else {
            ROSE
        };
        a.border(cell(i), color);
        corners(a, cell(i), color);
    }
    panels::left(a, p, r);
    if v.page != Page::Time {
        panels::right(a, p, r, v, hover.filter(|_| v.page == Page::Play));
    }
}

fn tag(a: &mut Art, cx: i32, top: i32, n: i32, c: u32, s: &str) {
    let w = (a.width(s, 16, 1) + 10).min(n - 2);
    a.shade([cx - w / 2, top, w, 18], DEEP, 222);
    if a.width(s, 16, 1) > w - 4 {
        a.fit(cx - w / 2 + 2, top + 1, w - 4, 15, c, s);
    } else {
        a.center(cx, top, 16, c, s);
    }
}

fn corners(a: &mut Art, [x, y, n, _]: Box4, c: u32) {
    for u in [x, x + n - 11] {
        for t in [y, y + n - 11] {
            a.rect([u, if t == y { t } else { t + 8 }, 11, 3], c);
            a.rect([if u == x { u } else { u + 8 }, t, 3, 11], c);
        }
    }
}

fn backdrop(a: &mut Art, tick: usize) {
    for i in 0..25 {
        a.rect([0, i * 32, W, 32], blend(SLATE, DEEP, i as u32 * 10));
    }
    for x in (0..W).step_by(32) {
        a.rect([x, 0, 1, H], BASE);
        a.rect([x, 0, 1, if x % 128 == 0 { 9 } else { 4 }], EDGE);
    }
    for i in 0..52 {
        let x = (i * 97 + 59) % W;
        let y = (i * 373 + H - (tick % 1600) as i32 / 2) % H;
        a.gem(x, y, 1 + i % 2, if i % 4 == 0 { GLASS } else { EDGE });
    }
}
