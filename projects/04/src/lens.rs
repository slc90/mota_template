//! Read-only projection of the current floor. Absolute tiles never leak into UI indices.
use crate::model::{Cell, Screen};
use mota_sim::{Action, At, Event, Fact, Id, Place, State, World};

mod journal;
mod objects;
pub use journal::{command, explain};
pub use objects::manual;

fn clipped(text: &str, limit: usize) -> String {
    let mut out: String = text.chars().take(limit).collect();
    if out.len() < text.len() {
        out.pop();
        out.push('…');
    }
    out
}

fn address(w: &World, at: At) -> String {
    format!("{}层{}", w.floor(at) + 1, w.grid.name(w.cell(at)))
}

fn icon(w: &World, s: &State, i: Id) -> usize {
    let x = &w.specs[i];
    let b = s.bodies[i];
    if b.down {
        15
    } else if b.active {
        x.open_icon.unwrap_or(x.icon)
    } else {
        x.icon
    }
}

fn label(w: &World, s: &State, i: Id) -> String {
    let b = s.bodies[i];
    let x = &w.specs[i];
    let suffix = if b.down {
        "·倒地"
    } else if b.active && x.brittle > 0 {
        "·已破"
    } else if b.active {
        "·已开"
    } else if b.target.is_some() {
        "·警觉"
    } else {
        ""
    };
    format!("{}{suffix}", x.name)
}

fn sale(w: &World, s: &State, i: Id) -> bool {
    w.specs[i].price > 0 && !s.bodies[i].claimed
}
fn tool(w: &World, s: &State) -> bool {
    s.held(w.player).any(|j| w.specs[j].tool)
}

fn inspect(w: &World, s: &State, at: At, ids: &[Id], seen: bool) -> Vec<String> {
    let here = w.player_at(s);
    let mut rows = Vec::new();
    let coord = w.grid.name(w.cell(at));
    let terrain = if w.walls[at] { "墙壁" } else { "空地" };
    let mut rest = ids.iter().copied().filter(|&i| i != w.player).rev();
    let first = rest.next().or_else(|| ids.first().copied());
    let title = first
        .map(|i| label(w, s, i))
        .unwrap_or_else(|| terrain.to_string());
    rows.push(clipped(&format!("{coord}  {title}"), 15));
    if w.walls[at] {
        rows.push("无法通行，试试绕路。".into());
        return rows;
    }
    let mut details = Vec::new();
    if let Some(id) = first {
        let others = rest.map(|j| label(w, s, j)).collect::<Vec<_>>();
        if !others.is_empty() {
            details.push(format!("同格：{}", others.join("、")));
        }
        let x = &w.specs[id];
        let b = s.bodies[id];
        if let Some((dest, n)) = b.target {
            details.push(format!("警觉：{} 余{n}回合", address(w, dest)));
        }
        if x.exit.is_some() && here != at {
            details.push("站上楼梯再换层".into());
        }
        if x.lock > 0 && !b.active {
            let has = s.held(w.player).any(|k| w.specs[k].key == x.lock);
            details.push(format!(
                "{}{}号钥匙",
                if has { "已带" } else { "需要" },
                x.lock
            ));
        }
        if sale(w, s, id) {
            details.push(if seen {
                format!("标价{}金·擅拿会被看见", x.price)
            } else {
                format!("标价{}金·当前无人目击", x.price)
            });
        }
        if (x.portable || b.down) && x.coins == 0 && w.load(s, w.player) + x.mass > w.capacity {
            details.push("太重，先放下别的物件".into());
        }
        if !b.down && !b.active && (x.damage >= s.hp || (x.brittle >= s.hp && !tool(w, s))) {
            details.push("生命不足，至少要剩1点".into());
        }
        if id == w.player {
            details.push("选空地走过去，或选物件".into());
        } else if w.dist(here, at) > 1
            && x.exit.is_none()
            && !b.active
            && (x.portable || w.solid(s, id) || b.down)
        {
            details.push("走到旁边，再选它互动".into());
        }
        if seen && !sale(w, s, id) {
            details.push("守卫视野内".into());
        }
        let specs = objects::attributes(w, s, id);
        if !specs.is_empty() {
            // Reserve at least one line for the selected object's own components.
            let mut buf = String::new();
            for bit in specs {
                if !buf.is_empty() && buf.chars().count() + 1 + bit.chars().count() > 15 {
                    break;
                }
                if !buf.is_empty() {
                    buf.push(' ');
                }
                buf.push_str(&bit);
            }
            details.insert(details.len().min(1), buf);
        }
    } else {
        if seen {
            details.push("守卫正看着这里".into());
        }
        match w.path(s, here, at) {
            Some(path) => details.push(format!("目前路线约 {} 步", path.len())),
            None => details.push("暂无可走的路线".into()),
        }
        details.push("每走一格结算一回合".into());
    }
    rows.extend(details.iter().take(3).map(|s| clipped(s, 15)));
    rows
}

pub fn board(v: &mut Screen, w: &World, s: &State, ground: usize, selected: At) {
    let here = w.player_at(s);
    let base = here - w.cell(here);
    let focus = if w.floor(selected) == w.floor(here) {
        selected
    } else {
        here
    };
    v.w = w.grid.0;
    v.h = w.grid.1;
    v.floor = w.floor(here) + 1;
    v.player = w.cell(here);
    v.selected = w.cell(focus);
    v.turn = s.turn;
    v.hp = s.hp;
    v.gold = s.gold;
    v.alarm = s.alarm;
    v.weight = w.load(s, w.player);
    v.capacity = w.capacity;
    v.bag = s
        .held(w.player)
        .map(|i| {
            let x = &w.specs[i];
            let flag = if x.fragile { "·易碎" } else { "" };
            (
                icon(w, s, i),
                format!("{}{}  重{}", label(w, s, i), flag, x.mass),
            )
        })
        .collect();
    v.cells.clear();
    for at in base..base + w.grid.area() {
        let mut ids = s.here(at).collect::<Vec<_>>();
        ids.sort_by_key(|&id| {
            let x = &w.specs[id];
            if id == w.player {
                3
            } else if x.pressure > 0 || x.exit.is_some() || s.bodies[id].active {
                0
            } else if w.solid(s, id) {
                2
            } else {
                1
            }
        });
        let seen = w.seen(s, at);
        if at == focus {
            v.inspect = inspect(w, s, at, &ids, seen);
        }
        let contents = if ids.is_empty() {
            if w.walls[at] { "墙壁" } else { "空地" }.to_owned()
        } else {
            ids.iter()
                .rev()
                .map(|&i| label(w, s, i))
                .collect::<Vec<_>>()
                .join("、")
        };
        v.cells.push(Cell {
            ground: ground + usize::from(w.walls[at]),
            seen,
            name: format!("{}   {contents}", w.grid.name(w.cell(at))),
            icons: ids.iter().map(|&i| icon(w, s, i)).collect(),
        });
    }
}
