//! Contact, walking and stairs. A trigger and a collision are independent:
//! e.g. a door opens on contact, but a beatable enemy is fought *on* its tile.
use crate::{
    combat, events, expr,
    model::{Data, SIDE, State, delta, inside},
};
use mota::grid::{Access, Grid};
use serde_json::Value;

mod route;
pub(crate) use route::route;

type Point = (i32, i32);
const NEIGHBORS: [Point; 4] = [(0, -1), (-1, 0), (1, 0), (0, 1)];

fn active(s: &State, f: usize, x: i32, y: i32) -> bool {
    !s.disabled(f, x, y) && !s.detached(f, x, y)
}

struct Cell<'a> {
    tile: &'a Value,
    data: &'a Value,
    trigger: &'a str,
    blocked: bool,
}

// Only an explicit location trigger overrides a built-in one. This matters for
// the red door on 10F and for the thieves / bosses replaced by other tiles.
fn cell<'a>(s: &State, d: &'a Data, f: usize, x: i32, y: i32) -> Cell<'a> {
    let n = s.tile(f, x, y);
    let tile = if n == 0 {
        &Value::Null
    } else {
        &d.maps[n.to_string()]
    };
    let (event, stairs) = if active(s, f, x, y) {
        let key = format!("{x},{y}");
        (
            &d.floors[f]["events"][&key],
            &d.floors[f]["changeFloor"][&key],
        )
    } else {
        (&Value::Null, &Value::Null)
    };
    let cls = d.class(n);
    let blocked = event["noPass"]
        .as_bool()
        .or_else(|| tile["noPass"].as_bool())
        .unwrap_or(n != 0 && cls != "items" && tile["canPass"] != true);
    let (trigger, data) = if !tile["event"].is_null() {
        ("action", &tile["event"])
    } else if !stairs.is_null() {
        ("changeFloor", stairs)
    } else {
        let trigger = event["trigger"]
            .as_str()
            .or_else(|| tile["trigger"].as_str())
            .unwrap_or(match cls {
                "enemys" | "enemy48" => "battle",
                "items" => "getItem",
                _ if !event.is_null() => "action",
                _ => "",
            });
        (trigger, event.get("data").unwrap_or(event))
    };
    Cell {
        tile,
        data,
        trigger,
        blocked,
    }
}

fn empowered(s: &State) -> bool {
    s.has("开启特性") && s.flag("对话能量").as_i64().unwrap_or(0) > 0
}

// A mouse path may finish on an interaction or damage square but must not
// silently spend keys, start a battle, or enter another floor en route.
pub(crate) fn access(s: &State, d: &Data, x: i32, y: i32) -> Access {
    if !inside(x, y) || s.tile(s.f, x, y) == 17 || s.bg(s.f, x, y) == 17 {
        return Access::Wall;
    }
    let c = cell(s, d, s.f, x, y);
    if !c.trigger.is_empty() {
        return Access::Target;
    }
    if c.blocked {
        return if empowered(s) {
            Access::Target
        } else {
            Access::Wall
        };
    }
    if s.fg(s.f, x, y) == 103 || combat::hazard(s, d, x, y) > 0 {
        Access::Target
    } else {
        Access::Free
    }
}

fn key_cost(tile: &Value) -> Option<(&str, i64)> {
    let (key, count) = tile["doorInfo"]["keys"].as_object()?.iter().next()?;
    Some((key, count.as_i64()?))
}

fn talk(s: &mut State, d: &Data, x: i32, y: i32, trader: bool) {
    let mut args = vec![Value::from(s.f), x.into(), y.into()];
    let name = if trader && s.flag(&expr::key(s, x, y, "switch:A")) != 1 {
        "商人"
    } else {
        args.push(i32::from(trader).into());
        "对话"
    };
    events::common(s, d, name, args, x, y);
}

pub(crate) fn step(s: &mut State, d: &Data, dir: &str) {
    if s.prompt.is_some() || s.end.is_some() || !matches!(dir, "up" | "down" | "left" | "right") {
        return;
    }
    s.dir = dir.to_owned();
    let (dx, dy) = delta(dir);
    let (f, ox, oy) = (s.f, s.x, s.y);
    let (x, y) = (ox + dx, oy + dy);
    let death = "你的生命太低了，进攻（进入）这个地方会导致死亡!!!";
    if s.hp <= 0 {
        s.tip = death.into();
        return;
    }
    let n = s.tile(f, x, y);
    if !inside(x, y) || n == 17 || s.bg(f, x, y) == 17 {
        return;
    }
    let c = cell(s, d, f, x, y);
    let id = d.id(n);
    let hazard = combat::hazard(s, d, x, y);
    let enemy = matches!(d.class(n), "enemys" | "enemy48");
    let blocked = if enemy {
        match combat::damage(s, d, id) {
            None => {
                let name = s.enemy(d, id)["name"].as_str().unwrap_or(id);
                s.tip = format!("{name}的防御太高，不可攻击");
                true
            }
            Some(loss) if loss >= s.hp - hazard => {
                s.tip = death.into();
                true
            }
            _ => false,
        }
    } else {
        c.blocked
    };
    if hazard >= s.hp {
        if !blocked {
            s.tip = "你的生命太低了，进入这个地方会导致死亡!!!".into();
        }
        return;
    }
    let key = key_cost(c.tile);
    let missing = key.filter(|(k, count)| d.items[*k].is_null() || s.item(k) < *count);
    let breach = blocked
        && empowered(s)
        && (enemy || c.trigger.is_empty() || !c.tile["event"].is_null() || missing.is_some());
    if breach {
        s.set_flag("对话能量", 0);
        s.set_tile(f, x, y, 0);
        // Removing a block this way must not also fire its coordinate event.
        s.disable(f, x, y, true);
        s.tip = "用神秘的力量摧毁了障碍！".into();
    } else if blocked && enemy {
        return;
    }

    let moving = !blocked || breach;
    let out = &d.maps[s.tile(f, ox, oy).to_string()]["outEvent"];
    if moving {
        (s.x, s.y) = (x, y);
        let energy = s.flag("对话能量").as_i64().unwrap_or(0);
        s.set_flag("对话能量", energy.saturating_sub(1));
        if hazard > 0 {
            s.hp -= hazard;
            s.tip = format!("你没有神圣盾不能防御，受到 {hazard} 点魔法伤害");
            s.cue = d.audio("阻激夹域").into();
        }
    }
    if !breach {
        match c.trigger {
            "action" => events::push(s, c.data, x, y),
            "changeFloor" => change_floor(s, d, c.data),
            "oldman" | "trader" => talk(s, d, x, y, c.trigger == "trader"),
            "getItem" => combat::take(s, d, id, x, y),
            "battle" => {
                combat::fight(s, d, id, x, y, false);
            }
            "openDoor" => {
                if let Some((k, _)) = missing {
                    s.tip = match d.items[k]["name"].as_str() {
                        Some(name) => format!("你的{name}不足！"),
                        None => "无法开启此门".into(),
                    };
                } else {
                    if let Some((k, count)) = key {
                        s.give(k, -count);
                    }
                    s.set_tile(f, x, y, 0);
                    s.cue = d.audio("开关门").into();
                    if let Some(actions) = d.floors[f]["afterOpenDoor"].get(format!("{x},{y}")) {
                        events::push(s, actions, x, y);
                    }
                }
            }
            _ => (),
        }
    }
    if moving && s.f == f {
        if !out.is_null() {
            events::push(s, out, ox, oy);
        }
        if s.fg(f, x, y) == 103 {
            push_wizards(s, d, x, y);
        }
    }
}

// 47F's flames are a foreground layer. A wizard retreats into an empty cell;
// if that cell was burning, move its line of fire with it.
fn push_wizards(s: &mut State, d: &Data, x: i32, y: i32) {
    let f = s.f;
    s.set_fg(f, x, y, 0);
    for (dx, dy) in NEIGHBORS {
        let (ax, ay) = (x + dx, y + dy);
        let (bx, by) = (ax + dx, ay + dy);
        if !inside(bx, by) || d.id(s.tile(f, ax, ay)) != "redWizard" {
            continue;
        }
        if s.raw_tile(f, bx, by) == 0 && cell(s, d, f, bx, by).trigger.is_empty() {
            s.set_tile(f, ax, ay, 0);
            s.set_tile(f, bx, by, d.num("redWizard"));
            if s.fg(f, bx, by) == 103 {
                let (cx, cy) = (bx + dx, by + dy);
                if inside(cx, cy) && cell(s, d, f, cx, cy).data.is_null() {
                    s.set_fg(f, cx, cy, 103);
                }
                s.set_fg(f, ax, ay, 103);
            }
        }
        s.set_fg(f, bx, by, 0);
    }
}

fn point(v: &Value) -> Option<Point> {
    let (x, y) = (
        i32::try_from(v[0].as_i64()?).ok()?,
        i32::try_from(v[1].as_i64()?).ok()?,
    );
    inside(x, y).then_some((x, y))
}

fn hidden(d: &Data, f: usize) -> bool {
    d.floors[f]["isHide"] == true
}

pub(crate) fn visited(s: &State, d: &Data, f: usize) -> bool {
    if f >= d.floors.len() {
        return false;
    }
    if hidden(d, f) {
        s.visited.contains(&f)
    } else {
        s.visited.range(f..).next().is_some()
    }
}

pub(crate) fn arrive(s: &mut State, d: &Data, f: usize, x: i32, y: i32) {
    let Some(floor) = d.floors.get(f) else {
        return;
    };
    if !inside(x, y) {
        return;
    }
    (s.f, s.x, s.y) = (f, x, y);
    if let Some(bgm) = floor["bgm"].as_str().filter(|_| !s.has("__bgm__")) {
        s.music = d.audio(bgm).into();
    }
    s.set_flag("对话能量", 0);
    let first = !visited(s, d, f);
    s.visited.insert(f);
    // Script actions are prepended; firstArrive must execute first.
    events::push(s, &floor["eachArrive"], x, y);
    if first {
        events::push(s, &floor["firstArrive"], x, y);
    }
}

pub(crate) fn change_floor(s: &mut State, d: &Data, v: &Value) {
    let f = match v["floorId"].as_str() {
        Some(":next") => (s.f + 1..d.floors.len()).find(|&i| !hidden(d, i)),
        Some(":before") => (0..s.f).rev().find(|&i| !hidden(d, i)),
        Some(":now") | None => Some(s.f),
        Some(id) => id.strip_prefix("MT").and_then(|i| i.parse().ok()),
    };
    let Some(f) = f.filter(|&i| i < d.floors.len()) else {
        return;
    };
    let loc = v["stair"]
        .as_str()
        .and_then(|k| point(&d.floors[f][k]))
        .or_else(|| point(&v["loc"]))
        .unwrap_or_else(|| s.pos());
    if let Some(dir @ ("up" | "down" | "left" | "right")) = v["direction"].as_str() {
        s.dir = dir.to_owned();
    }
    arrive(s, d, f, loc.0, loc.1);
}

pub(crate) fn direct_enabled(s: &State, d: &Data) -> bool {
    s.hp > 0
        && !empowered(s)
        && !s.has("cannotMoveDirectly")
        && d.floors[s.f]["cannotMoveDirectly"] != true
        && d.meta["flags"]["enableMoveDirectly"] != false
}

pub(crate) fn can_direct(s: &State, d: &Data, x: i32, y: i32) -> bool {
    s.pos() != (x, y) && direct_enabled(s, d) && connected(s, d, s.f, s.pos(), (x, y), true)
}

/// Original tryMoveDirectly order: destination, then west, north, south, east.
/// The last step onto a pickup, enemy, door or staircase is a normal contact.
pub(crate) fn shortcut(s: &State, d: &Data, x: i32, y: i32) -> Option<Vec<crate::play::Action>> {
    use crate::play::Action;
    if !inside(x, y)
        || s.x.abs_diff(x) + s.y.abs_diff(y) <= 1
        || !direct_enabled(s, d)
        || access(s, d, x, y) == Access::Wall
    {
        return None;
    }
    for (u, v, approach) in [
        (x, y, None),
        (x - 1, y, Some(Action::Right)),
        (x, y - 1, Some(Action::Down)),
        (x, y + 1, Some(Action::Up)),
        (x + 1, y, Some(Action::Left)),
    ] {
        if can_direct(s, d, u, v) {
            let mut route = vec![Action::Direct(u as u8, v as u8)];
            route.extend(approach);
            return Some(route);
        }
    }
    None
}

// The unupgraded wand can only cross clear corridors. Unlike walking, even
// nonlethal magic damage, a pickup or an empty scripted tile breaks the link.
fn connected(s: &State, d: &Data, f: usize, from: Point, to: Point, direct: bool) -> bool {
    if !inside(from.0, from.1) || !inside(to.0, to.1) {
        return false;
    }
    if from == to {
        return true;
    }
    let start = cell(s, d, f, from.0, from.1);
    if (start.trigger != "changeFloor" && (start.blocked || !start.trigger.is_empty()))
        || combat::hazard_at(s, d, f, from.0, from.1) != 0
    {
        return false;
    }
    let grid = Grid(SIDE, SIDE);
    let index = |(x, y): Point| x as usize + SIDE * y as usize;
    let mut routes = [0; SIDE * SIDE];
    grid.routes(index(from), &mut routes, |i| {
        let (x, y) = grid.xy(i);
        let (x, y) = (x as i32, y as i32);
        if !inside(x, y)
            || s.bg(f, x, y) == 17
            || s.tile(f, x, y) != 0
            || !cell(s, d, f, x, y).trigger.is_empty()
            || (direct && s.fg(f, x, y) == 103)
            || combat::hazard_at(s, d, f, x, y) != 0
        {
            Access::Wall
        } else {
            Access::Free
        }
    });
    routes[index(to)] != grid.area()
}

pub(crate) fn flight_error(s: &State, d: &Data) -> Option<&'static str> {
    if s.item("fly") <= 0 {
        return Some("你没有魔杖");
    }
    if d.floors[s.f]["canFlyFrom"] != true {
        return Some("魔杖似乎失效了");
    }
    let stair = |n| matches!(d.id(n), "upFloor" | "downFloor" | "portal");
    if d.meta["flags"]["flyNearStair"] != true
        || stair(s.tile(s.f, s.x, s.y))
        || NEIGHBORS
            .iter()
            .any(|&(dx, dy)| stair(s.tile(s.f, s.x + dx, s.y + dy)))
    {
        return None;
    }
    if !s.has("额外功能开关") {
        return Some("只有在楼梯边才能使用魔杖");
    }
    if !direct_enabled(s, d) {
        return Some("当前不能瞬间移动");
    }
    for y in 1..=11 {
        for x in 1..=11 {
            if stair(s.raw_tile(s.f, x, y))
                && NEIGHBORS
                    .iter()
                    .any(|&(dx, dy)| connected(s, d, s.f, s.pos(), (x + dx, y + dy), true))
            {
                return None;
            }
        }
    }
    Some("无法到达任何一个楼梯边")
}

// Fold the original recursive floorTofloor check outwards once in each
// direction. A hidden floor terminates the chain instead of needing stairs.
fn barriers(s: &State, d: &Data) -> Vec<Option<usize>> {
    let mut result = vec![None; d.floors.len()];
    if s.has("fly") {
        return result;
    }
    let landing = |f: usize, k: &str| point(&d.floors[f][k]);
    if !direct_enabled(s, d)
        || !landing(s.f, "downFloor").is_some_and(|p| connected(s, d, s.f, s.pos(), p, true))
    {
        result[s.f] = Some(s.f);
    }
    for up in [true, false] {
        let mut f = s.f;
        let mut barrier = None;
        loop {
            let next = if up { f + 1 } else { f.wrapping_sub(1) };
            if next >= d.floors.len() || (up && s.visited.range(next..).next().is_none()) {
                break;
            }
            if hidden(d, next) {
                barrier = None;
            } else if f != 0 && !hidden(d, f) {
                let path = if f == s.f {
                    landing(f, if up { "upFloor" } else { "downFloor" }).map(|to| (s.pos(), to))
                } else {
                    landing(f, "upFloor").zip(landing(f, "downFloor"))
                };
                if !path.is_some_and(|(a, b)| connected(s, d, f, a, b, false)) {
                    barrier = Some(f);
                }
            }
            result[next] = barrier;
            f = next;
        }
    }
    result
}

fn destination(s: &State, d: &Data, f: usize) -> Option<Point> {
    let floor = d.floors.get(f)?;
    if floor["canFlyTo"] != true || !visited(s, d, f) {
        return None;
    }
    point(&floor[if s.f <= f { "downFloor" } else { "upFloor" }])
}

pub(crate) fn flights(s: &State, d: &Data) -> Vec<usize> {
    if flight_error(s, d).is_some() {
        return Vec::new();
    }
    let barriers = barriers(s, d);
    (0..d.floors.len())
        .filter(|&f| barriers[f].is_none() && destination(s, d, f).is_some())
        .collect()
}

pub(crate) fn fly(s: &mut State, d: &Data, f: usize) {
    if let Some(error) = flight_error(s, d) {
        s.tip = error.into();
        return;
    }
    let Some((x, y)) = destination(s, d, f) else {
        s.tip = "无法飞往该层！".into();
        return;
    };
    if let Some(b) = barriers(s, d)[f] {
        let title = d.floors[f]["title"].as_str().unwrap_or("该层");
        s.tip = format!("无法飞往{title}！因为MT{b}存在障碍");
        return;
    }
    arrive(s, d, f, x, y);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game() -> (Data, State) {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let d = Data::load(&root).unwrap();
        let s = State::new(&d);
        (d, s)
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn route_44_collects_potion_before_shield() {
        use crate::play::Action::Up;
        let (d, mut s) = game();
        s.set_flag("魔法免疫", false);
        s.set_tile(44, 6, 8, 0);
        arrive(&mut s, &d, 44, 6, 8);
        let before = s.clone();
        let path = route(&s, &d, 6, 6).unwrap();
        assert_eq!(path, [Up, Up]);
        assert_eq!(s, before);
        for a in path {
            step(&mut s, &d, a.direction().unwrap());
        }
        assert_eq!(s.pos(), (6, 6));
        assert!(s.hp > before.hp && s.has("魔法免疫"));
        assert_eq!(s.tile(44, 6, 7), 0);
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn route_preserves_detours_and_only_bumps_the_target() {
        use crate::play::Action::*;
        let (d, mut s) = game();
        arrive(&mut s, &d, 0, 1, 1);
        s.set_tile(0, 2, 1, 31);
        assert_eq!(route(&s, &d, 3, 1).unwrap(), [Down, Right, Right, Up]);
        assert_eq!(route(&s, &d, 1, 1).unwrap(), [Turn]);
        assert!(route(&s, &d, 0, 1).is_none());
        s.set_tile(0, 1, 2, 1);
        s.give("yellowKey", 1);
        for n in [81, 201, 121] {
            s.set_tile(0, 2, 1, n);
            assert!(route(&s, &d, 3, 1).is_none());
            assert_eq!(route(&s, &d, 2, 1).unwrap(), [Right]);
        }
        s.set_tile(0, 2, 1, 0);
        s.set_fg(0, 2, 1, 103);
        assert!(route(&s, &d, 3, 1).is_none());
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn route_rejects_cumulatively_lethal_damage() {
        use crate::play::Action::*;
        let (d, mut s) = game();
        arrive(&mut s, &d, 0, 1, 1);
        s.set_flag("魔法免疫", false);
        s.set_tile(0, 1, 2, 1);
        for x in [2, 3] {
            s.set_tile(0, x, 2, d.num("redWizard"));
        }
        s.hp = 400;
        assert!(route(&s, &d, 4, 1).is_none());
        s.hp += 1;
        assert_eq!(route(&s, &d, 4, 1).unwrap(), [Right, Right, Right]);
        // A longer route through an item is safer than two fields of fire.
        s.set_tile(0, 1, 2, 21);
        s.set_tile(0, 2, 2, 0);
        let path = route(&s, &d, 4, 1).unwrap();
        assert_eq!(path[0], Down);
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn capture_and_jailbreak() {
        let (d, mut s) = game();
        arrive(&mut s, &d, 3, 2, 11);
        for dir in ["right", "right", "right", "up", "up"] {
            step(&mut s, &d, dir);
        }
        events::run(&mut s, &d);
        assert!(s.prompt.as_ref().unwrap().text.contains("魔王"));
        events::choose(&mut s, &d, 0);
        events::choose(&mut s, &d, 0);
        assert_eq!((s.f, s.pos(), s.hp, s.atk, s.def), (2, (3, 8), 400, 10, 10));
        assert!(s.disabled(3, 5, 9));
        for _ in 0..3 {
            events::choose(&mut s, &d, 0); // the three wake-up lines
        }
        step(&mut s, &d, "up");
        events::run(&mut s, &d);
        events::choose(&mut s, &d, 0);
        assert_eq!(s.tile(2, 2, 7), 0);
        assert_eq!(d.id(s.tile(2, 1, 9)), "thief");
        for dir in ["up", "left", "left", "down", "down"] {
            step(&mut s, &d, dir);
        }
        events::run(&mut s, &d);
        assert!(s.prompt.as_ref().unwrap().text.contains("逃出来"));
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn doors_and_wall_triggers() {
        let (d, mut s) = game();
        arrive(&mut s, &d, 10, 6, 10);
        step(&mut s, &d, "up");
        assert_eq!(s.tile(10, 6, 9), 83);
        s.give("redKey", 1);
        step(&mut s, &d, "up");
        assert_eq!(
            (s.pos(), s.tile(10, 6, 9), s.item("redKey")),
            ((6, 10), 0, 0)
        );
        assert_eq!(cell(&s, &d, 10, 6, 9).trigger, "action");
        arrive(&mut s, &d, 19, 5, 4);
        step(&mut s, &d, "right"); // bump the first fake wall, then cross it
        step(&mut s, &d, "right");
        assert_eq!(s.pos(), (6, 4));
        step(&mut s, &d, "up");
        events::run(&mut s, &d);
        assert_eq!(d.id(s.tile(19, 6, 3)), "cross");
        arrive(&mut s, &d, 23, 4, 11);
        assert!(access(&s, &d, 4, 10) == Access::Target);
        step(&mut s, &d, "up");
        events::run(&mut s, &d);
        assert_eq!(d.id(s.tile(23, 4, 10)), "yellowWall");
        assert!(access(&s, &d, 4, 10) == Access::Wall);
        s.set_flag("开启特性", true);
        s.set_flag("对话能量", 2);
        step(&mut s, &d, "up");
        assert_eq!(s.pos(), (4, 10));
        assert!(!empowered(&s));
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn fire_checks_damage_before_pushing_wizard() {
        let (d, mut s) = game();
        arrive(&mut s, &d, 47, 1, 7);
        s.set_flag("魔法免疫", false);
        s.hp = 200;
        step(&mut s, &d, "down");
        assert_eq!(s.pos(), (1, 7));
        assert_eq!(s.fg(47, 1, 8), 103);
        s.hp += 1;
        step(&mut s, &d, "down");
        assert_eq!((s.pos(), s.hp), ((1, 8), 1));
        assert_eq!(d.id(s.tile(47, 1, 10)), "redWizard");
        assert_eq!(s.tile(47, 1, 9), 0);
        assert_eq!([8, 9, 10, 11].map(|y| s.fg(47, 1, y)), [0, 103, 0, 103]);
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn flights_and_hidden_floor() {
        let (d, mut s) = game();
        s.give("fly", 1);
        assert!(flights(&s, &d).is_empty());
        arrive(&mut s, &d, 2, 1, 10);
        assert!(flights(&s, &d).contains(&1));
        s.set_tile(2, 1, 6, 1);
        assert!(!flights(&s, &d).contains(&1));
        s.set_flag("fly", true);
        fly(&mut s, &d, 1);
        assert_eq!((s.f, s.pos()), (1, (2, 1)));
        arrive(&mut s, &d, 43, 1, 10);
        step(&mut s, &d, "down");
        assert_eq!((s.f, s.pos()), (45, (2, 1)));
        assert!(!flights(&s, &d).contains(&44));
        step(&mut s, &d, "left");
        assert_eq!((s.f, s.pos()), (43, (1, 10)));
    }
}
