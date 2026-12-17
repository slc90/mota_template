use super::*;

pub(super) fn risk(f: &Report) -> u32 {
    if !f.safe {
        ROSE
    } else if f.loss == Some(0) {
        LIGHT
    } else {
        SUN
    }
}

pub(super) fn critical(f: &Report) -> String {
    if f.need > 0 {
        format!("破防需攻击 +{}", f.need)
    } else if let Some(d) = f.critical {
        format!("临界 +{d} 攻   ·   省血 {:+}", f.saving)
    } else {
        "无下一攻击临界".into()
    }
}

// Independent encounters with the same snapshot. A blocked encounter is not a zero-loss win.
fn floor(p: &Project, r: &Run, h: &Hero) -> (i64, usize) {
    let mut sum = 0;
    let mut blocked = 0;
    for &id in &r.room().objects {
        if let Some(e) = p.enemy(id) {
            match forecast(h, e).loss {
                Some(d) => sum += i64::from(d),
                None => blocked += 1,
            }
        }
    }
    (sum, blocked)
}

fn header(a: &mut Art, title: &str, note: &str) {
    frame(a, [112, 58, 1056, 684]);
    heading(a, 150, 92, 402, title);
    a.fit(603, 92, 369, 18, SUN, note);
    button(a, [1000, 82, 132, 40], "back", "Esc 返回", false);
    a.rect([566, 143, 1, 554], EDGE);
}

fn total(a: &mut Art, p: &Project, r: &Run, next: &Hero, y: i32) {
    let (before, old) = floor(p, r, &r.hero);
    let (after, new) = floor(p, r, next);
    a.rect([596, y, 532, 111], SLATE);
    a.fit(
        614,
        y + 15,
        492,
        19,
        WHITE,
        &format!("整层损血   {before}  →  {after}     未破防   {old}  →  {new}"),
    );
    if old == new {
        let gain = before - after;
        a.fit(
            614,
            y + 48,
            492,
            17,
            if gain < 0 { ROSE } else { LIGHT },
            &format!("合计省血  {gain:+}"),
        );
    } else {
        a.fit(
            614,
            y + 48,
            492,
            17,
            SUN,
            "可破防数量变化，两侧合计范围不同",
        );
    }
    a.fit(
        614,
        y + 80,
        492,
        15,
        DIM,
        "按相同状态逐只独立估算，计入致命战斗，排除未破防目标。",
    );
}

pub(super) fn trade(a: &mut Art, p: &Project, r: &Run, v: &View) {
    let h = &r.hero;
    let shop = v.page == Page::Shop;
    let title = if shop { "商店" } else { "背包与装备" };
    header(
        a,
        title,
        &format!(
            "持有 {} 金币     能量 {} / {}",
            h.gold,
            h.energy,
            Hero::MAX_ENERGY
        ),
    );
    let icons: &[u8] = if shop {
        &[20, 21, 22, 0, 0, 25]
    } else {
        &[24, 0, 0, 27, 28, 29, 30, 31]
    };
    // Pointer motion already updates View::cursor. A stationary mouse must not
    // override keyboard selection or preview a different item from Enter.
    let focus = v.cursor;
    for (i, s) in v.options.iter().enumerate() {
        let b = [149, 147 + i as i32 * 58, 389, 51];
        row(
            a,
            b,
            i,
            v.cursor,
            s,
            icons.get(i).copied().filter(|id| *id != 0),
        );
    }
    let tip = if shop {
        "悬停预览买入效果，点击直接购买。"
    } else {
        "同类装备互换；技能仅作用于下一场胜利。"
    };
    a.fit(150, 683, 388, 16, DIM, tip);
    let preview = if shop {
        h.preview_buy(focus)
    } else {
        h.preview_item(focus)
    };
    let fail = preview.as_ref().err().cloned();
    // Even without enough funds, use the real purchase path for the hypothetical bonus.
    let next = preview.unwrap_or_else(|_| {
        if shop {
            let mut credit = h.clone();
            credit.gold = i32::MAX;
            if let Ok(mut trial) = credit.preview_buy(focus) {
                trial.gold = h.gold.saturating_sub(i32::MAX - trial.gold);
                return trial;
            }
        }
        h.clone()
    });
    if let Some(s) = v.options.get(focus) {
        a.fit(603, 152, 520, 22, WHITE, s);
    }
    let status = fail
        .as_deref()
        .unwrap_or(if shop { "可购买" } else { "可使用" });
    let signal = if fail.is_some() { ROSE } else { LIGHT };
    a.fit(
        603,
        195,
        518,
        17,
        signal,
        &format!("{status}    /    当前  →  预览"),
    );
    let (atk, def) = h.power();
    let (na, nd) = next.power();
    let (ma, md) = h.magic();
    let (nm, ns) = next.magic();
    let last = if shop {
        ("金币", h.gold, next.gold)
    } else {
        ("补给", h.supplies, next.supplies)
    };
    for (i, (name, x, z)) in [
        ("有效攻击", atk, na),
        ("有效防御", def, nd),
        ("魔攻", ma, nm),
        ("魔防", md, ns),
        ("生命", h.hp, next.hp),
        ("镐", h.picks, next.picks),
        last,
    ]
    .into_iter()
    .enumerate()
    {
        let t = 243 + 34 * i as i32;
        let color = if x == z {
            DIM
        } else if x < z {
            LIGHT
        } else {
            ROSE
        };
        a.text(604, t, 17, PAPER, name);
        a.right(839, t, 17, DIM, &x.to_string());
        a.center(878, t, 17, DIM, "→");
        a.fit(927, t, 189, 18, color, &z.to_string());
    }
    a.fit(604, 494, 512, 17, PAPER, &next.status());
    total(a, p, r, &next, 545);
    a.fit(
        604,
        683,
        518,
        16,
        DIM,
        "方向键切换  ·  回车确认高亮项  ·  数字键直接选择",
    );
}

pub(super) fn book(a: &mut Art, p: &Project, r: &Run, v: &View) {
    let mut sim = r.hero.clone();
    sim.atk = sim.atk.saturating_add(v.delta_atk).max(0);
    sim.def = sim.def.saturating_add(v.delta_def).max(0);
    let (atk, def) = sim.power();
    header(
        a,
        "本层手册",
        &format!("模拟有效攻击  {atk}     防御  {def}"),
    );
    let ids = r.monsters();
    let focus = v.cursor;
    for (i, (&id, name)) in ids.iter().zip(&v.options).enumerate() {
        let b = [149, 143 + i as i32 * 44, 390, 39];
        if let Some(e) = p.enemy(id) {
            let f = forecast(&sim, e);
            let count = r.room().objects.iter().filter(|&&x| x == id).count();
            let label = format!("{name}  ×{count}");
            let [x, y, _, height] = b;
            row(a, [x, y, 271, height], i, v.cursor, &label, Some(id));
            a.rect([x + 275, y, 115, height], SLATE);
            let loss = f
                .loss
                .map_or_else(|| "未破防".into(), |d| format!("损血 {d}"));
            a.fit(x + 286, y + 10, 98, 16, risk(&f), &loss);
            a.action(b, (i + 1).to_string());
        }
    }
    a.fit(
        149,
        686,
        389,
        15,
        DIM,
        "方向键或点击切换  ·  模拟不改变实际属性",
    );
    let Some(&id) = ids.get(focus) else {
        a.center(854, 384, 24, LIGHT, "本层已无敌人");
        return;
    };
    let Some(e) = p.enemy(id) else { return };
    let f = forecast(&sim, e);
    a.actor(id as usize, 596, 143, 90);
    a.fit(709, 149, 410, 23, WHITE, &e.name);
    a.fit(
        709,
        193,
        410,
        17,
        PAPER,
        &format!(
            "生命 {}    攻 {}    防 {}    金 +{}    经验 +{}",
            e.hp, e.atk, e.def, e.gold, e.xp
        ),
    );
    paragraph(a, [603, 249, 512, 92], 17, DIM, &e.traits());
    a.fit(603, 359, 514, 20, risk(&f), &f.summary);
    a.fit(603, 399, 510, 17, BLUE, &critical(&f));
    let before = forecast(&r.hero, e);
    let gain = match (before.loss, f.loss) {
        (Some(x), Some(y)) => format!("单场省血 {:+}     防御再 +1 省血 {:+}", x - y, f.benefit),
        (None, Some(_)) => format!("已能破防     防御再 +1 省血 {:+}", f.benefit),
        _ => "尚未破防，无法计算单场收益".into(),
    };
    a.fit(603, 433, 510, 17, LIGHT, &gain);
    for (i, (stat, d, minus, plus)) in [
        ("攻", v.delta_atk, "atk-", "atk+"),
        ("防", v.delta_def, "def-", "def+"),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 597 + i as i32 * 214;
        button(a, [x, 492, 47, 41], minus, "−", false);
        a.center(x + 99, 502, 17, SUN, &format!("{stat} {d:+}"));
        button(a, [x + 151, 492, 47, 41], plus, "+", false);
    }
    button(a, [1026, 492, 101, 41], "reset", "重置", false);
    total(a, p, r, &sim, 573);
}
