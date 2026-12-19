//! One bounded `autoClear` pass. Objects are removed in BFS order without moving
//! the hero; a rejected square is not reconsidered until the next player step.
use crate::{
    combat, events,
    model::{Data, State, inside},
    movement::direct_enabled,
};
use serde_json::Value;
use std::collections::VecDeque;

fn safe_enemy(s: &State, d: &Data, id: &str, loc: &str) -> bool {
    let enemy = s.enemy(d, id);
    let floor = &d.floors[s.f];
    if !floor["events"][loc].is_null()
        || ["beforeBattle", "afterBattle"]
            .iter()
            .any(|&field| !floor[field][loc].is_null() || !enemy[field].is_null())
    {
        return false;
    }
    // Negative status, self-destruct, degeneration, support or forced motion.
    let forbidden = |v: &Value| matches!(v.as_i64(), Some(12..=14 | 19 | 21 | 26..=29));
    let special = &enemy["special"];
    !forbidden(special)
        && !special.as_array().is_some_and(|a| a.iter().any(forbidden))
        && combat::damage(s, d, id) == Some(0)
}

pub fn resolve(s: &mut State, d: &Data) {
    let switches = s.flag("__auto__");
    let battle = switches["battle"] == true;
    let wall = switches["wall"] == true;
    let skip_potions = switches["item"] == "nopotion";
    let item = skip_potions || switches["item"] == true;
    let (f, origin) = (s.f, s.pos());
    // The original extra-functions switch hides the menu but preserves all
    // enabled auto flags. Switching the menu off does not revoke a choice.
    if !(battle || item || wall)
        || s.prompt.is_some()
        || !s.script.idle()
        || s.end.is_some()
        || !inside(s.x, s.y)
        || !direct_enabled(s, d)
    {
        return;
    }
    let floor = &d.floors[f];
    let start = s.tile(f, s.x, s.y);
    let loc = format!("{},{}", s.x, s.y);
    if !floor["events"][&loc].is_null()
        || !floor["changeFloor"][&loc].is_null()
        || (start != 0 && d.class(start) != "items")
        || d.id(s.bg(f, s.x, s.y)) == "ski"
    {
        return;
    }
    let gentle = d.meta["flags"]["enableGentleClick"] == true;
    let adjacent_only = combat::hazard(s, d, s.x, s.y) > 0;
    if adjacent_only && !gentle {
        return;
    }

    let mut queue = VecDeque::from([origin]);
    let mut seen = [[false; 13]; 13];
    seen[s.y as usize][s.x as usize] = true;
    while let Some((ax, ay)) = queue.pop_front() {
        // Source utils.scan: order affects pickups and damage on later checks.
        for (dx, dy) in [(0, -1), (-1, 0), (0, 1), (1, 0)] {
            let (x, y) = (ax + dx, ay + dy);
            if !inside(x, y) || seen[y as usize][x as usize] {
                continue;
            }
            seen[y as usize][x as usize] = true;
            let bg = s.bg(f, x, y);
            if bg == 17 || d.id(bg) == "ski" || s.fg(f, x, y) == 103 {
                continue;
            }
            let n = s.tile(f, x, y);
            let loc = format!("{x},{y}");
            if !s.disabled(f, x, y)
                && !s.detached(f, x, y)
                && (!floor["events"][&loc].is_null() || !floor["changeFloor"][&loc].is_null())
            {
                continue;
            }
            if n != 0 {
                let id = d.id(n);
                let danger = combat::hazard(s, d, x, y) > 0;
                if !d.maps[n.to_string()]["event"].is_null() {
                    continue;
                }
                if battle
                    && d.class(n).starts_with("enemy")
                    && !danger
                    && safe_enemy(s, d, id, &loc)
                {
                    if !combat::fight(s, d, id, x, y, false) {
                        return;
                    }
                } else if item && d.class(n) == "items" && (!danger || gentle) {
                    if skip_potions
                        && matches!(
                            id,
                            "redPotion"
                                | "bluePotion"
                                | "greenPotion"
                                | "yellowPotion"
                                | "superPotion"
                        )
                    {
                        continue;
                    }
                    combat::take(s, d, id, x, y);
                } else if wall
                    && (n == 2
                        || (n == 5 && s.item("snow") > 0 && d.items["snow"]["cls"] == "constants"))
                {
                    // Not an openDoor action: no keys, no door callbacks. Tile 3 stays.
                    s.set_tile(f, x, y, 0);
                } else {
                    continue;
                }
                events::run(s, d);
                if s.prompt.is_some()
                    || s.end.is_some()
                    || s.f != f
                    || s.pos() != origin
                    || !direct_enabled(s, d)
                {
                    return;
                }
            }
            if !adjacent_only && s.tile(f, x, y) == 0 && combat::hazard(s, d, x, y) == 0 {
                queue.push_back((x, y));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn data() -> Data {
        Data::load(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap()
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn switches_and_reachability() {
        let d = data();
        let mut s = State::new(&d);
        (s.f, s.x, s.y) = (0, 1, 3);
        for x in 1..=11 {
            for y in 1..=11 {
                s.set_tile(0, x, y, 1);
            }
        }
        for (x, n) in [0, 201, 21, d.num("redPotion"), 2, 5, 23, 3, 22]
            .into_iter()
            .enumerate()
        {
            s.set_tile(0, x as i32 + 1, 3, n);
        }
        let before = s.clone();
        resolve(&mut s, &d);
        assert_eq!(s, before);
        s.set_flag(
            "__auto__",
            json!({"battle":true,"item":"nopotion","wall":true}),
        );
        resolve(&mut s, &d);
        assert_eq!(s.hp, before.hp);
        assert!(s.money > before.money);
        assert_eq!(s.item("yellowKey"), 1);
        assert_eq!(s.tile(0, 5, 3), 2);
        s.set_flag("__auto__", json!({"item":true,"wall":true}));
        resolve(&mut s, &d);
        assert_eq!(s.tile(0, 5, 3), 0);
        assert_eq!(s.tile(0, 6, 3), 5);
        s.give("snow", 1);
        resolve(&mut s, &d);
        assert_eq!(s.item("redKey"), 1);
        assert_eq!(s.item("blueKey"), 0);
        assert_eq!(s.pos(), before.pos());
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn event_guards_and_pickup_callback() {
        let d = data();
        let mut s = State::new(&d);
        s.set_flag("__auto__", json!({"battle":true,"item":true}));
        s.x = 3;
        s.set_tile(1, 3, 11, 0);
        s.set_flag("cannotMoveDirectly", true);
        resolve(&mut s, &d);
        assert!(!s.has("fly"));
        s.set_flag("cannotMoveDirectly", false);
        s.set_flag("魔法免疫", false);
        s.set_tile(1, 2, 10, d.num("brownWizard"));
        resolve(&mut s, &d);
        assert!(!s.has("fly")); // Magic damage on the pickup tile.
        s.set_tile(1, 2, 10, 0);
        s.set_fg(1, 2, 11, 103);
        resolve(&mut s, &d);
        assert!(!s.has("fly"));
        s.set_fg(1, 2, 11, 0);
        resolve(&mut s, &d);
        assert!(s.has("fly")); // MT1 2,11 afterGetItem
        s.f = 2;
        assert!(!safe_enemy(&s, &d, "greenSlime", "6,2")); // afterBattle
        assert!(!safe_enemy(&s, &d, "poisonBat", "3,3"));
        s.atk = 1;
        s.def = 0;
        assert!(!safe_enemy(&s, &d, "greenSlime", "3,3"));
    }
}
