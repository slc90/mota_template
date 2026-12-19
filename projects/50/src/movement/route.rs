//! Keep existing clear-floor paths stable. Only search through pickups and
//! magic fields if the destination isn't reachable by the ordinary grid.
use super::{access, cell};
use crate::{
    combat,
    model::{Data, SIDE, State, inside},
    play::Action,
};
use mota::grid::{Access, Grid};
use std::{cmp::Reverse, collections::BinaryHeap};

const GRID: Grid = Grid(SIDE, SIDE);
const AREA: usize = SIDE * SIDE;

pub(crate) fn route(s: &State, d: &Data, x: i32, y: i32) -> Option<Vec<Action>> {
    if !inside(x, y) || !inside(s.x, s.y) {
        return None;
    }
    if s.pos() == (x, y) {
        return Some(vec![Action::Turn]);
    }
    if s.hp <= 0 || access(s, d, x, y) == Access::Wall {
        return None;
    }
    let start = GRID.index(s.x as usize, s.y as usize)?;
    let target = GRID.index(x as usize, y as usize)?;
    let mut prev = [AREA; AREA];
    GRID.routes(start, &mut prev, |i| {
        let (x, y) = GRID.xy(i);
        access(s, d, x as i32, y as i32)
    });
    if prev[target] == AREA || combat::hazard(s, d, x, y) >= s.hp {
        fallback(s, d, start, target, &mut prev)?;
    }
    let mut path = vec![];
    let mut i = target;
    while i != start {
        path.push(match i as i32 - prev[i] as i32 {
            1 => Action::Right,
            -1 => Action::Left,
            n if n > 0 => Action::Down,
            _ => Action::Up,
        });
        i = prev[i];
    }
    path.reverse();
    Some(path)
}

// As in _automaticRoute_bfs, contact with an obstacle is allowed at the
// destination only. A heap insertion counter preserves Grid's tie order.
fn fallback(s: &State, d: &Data, start: usize, target: usize, prev: &mut [usize]) -> Option<()> {
    let mut queue = BinaryHeap::new();
    let mut serial = 0;
    let mut best = [(true, i128::MAX); AREA];
    let mut states = vec![None; AREA];
    states[start] = Some(s.clone());
    best[start] = (false, 0);
    queue.push(Reverse((best[start], serial, start)));
    while let Some(Reverse((score, _, i))) = queue.pop() {
        if score != best[i] {
            continue;
        }
        let here = states[i].take()?;
        for k in GRID.around(i) {
            if best[k] <= score {
                continue;
            }
            let (x, y) = GRID.xy(k);
            let (x, y) = (x as i32, y as i32);
            if !inside(x, y) || s.bg(s.f, x, y) == 17 {
                continue;
            }
            let damage = combat::hazard(&here, d, x, y);
            if damage >= here.hp {
                continue;
            }
            if k == target {
                prev[k] = i;
                return Some(());
            }
            let c = cell(s, d, s.f, x, y);
            if c.blocked
                || s.fg(s.f, x, y) == 103
                || !matches!(c.trigger, "" | "getItem")
                || !c.data.is_null()
                || (c.trigger == "getItem"
                    && !d.floors[s.f]["afterGetItem"][format!("{x},{y}")].is_null())
            {
                continue;
            }
            let id = d.id(s.tile(s.f, x, y));
            let avoid =
                s.has("__potionNoRouting__") && (id.ends_with("Potion") || id == "greenGem");
            let cost = score.1 + 1 + 100 * (i128::from(damage) + i128::from(avoid));
            let next_score = (score.0 || damage > 0, cost);
            if next_score >= best[k] {
                continue;
            }
            // Use the actual item effects without firing location events or
            // changing the live state. Damage is paid *before* any healing.
            let mut next = here.clone();
            next.hp -= damage;
            if c.trigger == "getItem" {
                combat::take(&mut next, d, id, -1, -1);
            }
            states[k] = Some(next);
            best[k] = next_score;
            prev[k] = i;
            serial += 1;
            queue.push(Reverse((next_score, serial, k)));
        }
    }
    None
}
