//! Describe the components, not the illustration. A key may also be merchandise
//! and a fragile parcel; a fallen guard may be carried or used on a scale.
use super::*;

pub(super) fn attributes(w: &World, s: &State, i: Id) -> Vec<String> {
    let x = &w.specs[i];
    let b = s.bodies[i];
    let mut parts = Vec::new();
    if let Some(p) = x.exit {
        parts.push(format!("通往{}", address(w, p)));
    }
    if x.pressure > 0 {
        if let Some(at) = b.at() {
            parts.push(format!("称重{}/{}", w.pressure(s, at), x.pressure));
        }
    }
    if x.channel > 0 {
        parts.push(format!("{}号线路", x.channel));
    }
    if !b.down {
        if x.sight > 0 {
            parts.push(format!("视{}", x.sight));
        }
        if x.hearing > 0 {
            parts.push(format!("听{}", x.hearing));
        }
        if x.damage > 0 {
            parts.push(format!("击倒耗{}血", x.damage));
        }
        if x.patrol {
            parts.push("会调查".into());
        }
    }
    if x.brittle > 0 && !b.active {
        if tool(w, s) {
            parts.push("带工具·无伤".into());
        }
        parts.push(format!("徒手耗{}血", x.brittle));
    }
    if x.lock > 0 && !b.active {
        parts.push(format!("锁号{}", x.lock));
    }
    if x.key > 0 {
        parts.push(format!("钥匙号{}", x.key));
    }
    if x.tool {
        parts.push("破墙工具".into());
    }
    if x.coins > 0 {
        parts.push(format!("可得{}金", x.coins));
    }
    if x.mass > 0 {
        parts.push(format!("重{}", x.mass));
    }
    if x.fragile {
        parts.push("易碎".into());
    }
    if sale(w, s, i) {
        parts.push(format!("售价{}金", x.price));
    }
    if x.portable || b.down {
        parts.push(
            if x.mass <= 2 {
                "可拿可投"
            } else {
                "可拿不可投"
            }
            .into(),
        );
    }
    if x.portable && w.solid(s, i) && x.price == 0 {
        parts.push("可推".into());
    }
    if w.solid(s, i) && i != w.player {
        parts.push("挡路".into());
    }
    if let Some((at, n)) = b.target {
        parts.push(format!("调查{}，余{n}回合", address(w, at)));
    }
    parts
}

fn entry(w: &World, s: &State, id: Id, out: &mut Vec<String>) {
    let at = match s.bodies[id].place {
        Place::Held(_) => "邮包".into(),
        Place::Tile(p) => w.grid.name(w.cell(p)),
        Place::Gone => return,
    };
    let mut row = format!("{at}  {}", clipped(&label(w, s, id), 20));
    let parts = attributes(w, s, id);
    for piece in parts {
        if row.chars().count() + piece.chars().count() + 2 > 36 {
            out.push(row);
            row = String::from("  续");
        }
        row.push_str("  ");
        row.push_str(&piece);
    }
    out.push(row);
}

pub fn manual(w: &World, s: &State) -> Vec<String> {
    let here = w.player_at(s);
    let floor = w.floor(here);
    let mut lines = vec![
        format!(
            "派送须知  /  你在{}。A1 是左上角，字母为列。",
            address(w, here)
        ),
        "同格或上下左右相邻即可拿取。站上楼梯才可换层。".into(),
        "标价物可购买或擅拿。擅拿、破墙、击倒被目击才报警。".into(),
        "视野是十字直线，墙和挡路物可遮挡。被看见不等于报警。".into(),
        "噪音不怕墙，按横竖距离算，取听力和声响范围的较小值。".into(),
        "重≤2可沿直线投至多3格。普通响4格，易碎品投碎响7格。".into(),
        "巡逻者闻声调查最多8回合，再返岗。换层后仍会行动。".into(),
        "邻门用同号钥匙，不消耗。破墙响7格，带工具不损生命。".into(),
        "击倒响6格，倒地后可搬。耗血动作至少须保留1点生命。".into(),
        "秤台算人、负重及同格物件。达标后永久开启同号线路。".into(),
        format!(
            "第{}层清单  /  身重{}，背负{} / {}，金币{}",
            floor + 1,
            w.specs[w.player].mass,
            w.load(s, w.player),
            w.capacity,
            s.gold
        ),
    ];
    for id in s.held(w.player) {
        entry(w, s, id, &mut lines);
    }
    let base = here - w.cell(here);
    for at in base..base + w.grid.area() {
        for id in s.here(at) {
            entry(w, s, id, &mut lines);
        }
    }
    lines.into_iter().map(|s| clipped(&s, 36)).collect()
}
