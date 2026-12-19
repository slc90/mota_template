//! Native rules for the 51-floor project's monsters, pickups and tools.
use crate::{
    events,
    model::{Data, State, inside},
    movement,
};
use serde_json::Value;

// utils.scan order matters when a bomb queues several afterBattle scripts.
const SCAN: [(i32, i32); 4] = [(0, -1), (-1, 0), (0, 1), (1, 0)];

fn num(v: &Value) -> i64 {
    v.as_i64()
        .unwrap_or_else(|| v.as_f64().unwrap_or_default().floor() as i64)
}

fn special(enemy: &Value, code: i64) -> bool {
    match &enemy["special"] {
        Value::Array(xs) => xs.iter().any(|v| num(v) == code),
        v => num(v) == code,
    }
}

/// The book and the pre-battle check both use unsigned damage, even in 疯狂加血.
pub(crate) fn damage(s: &State, d: &Data, id: &str) -> Option<i64> {
    let e = s.enemy(d, id);
    let hp = num(&e["hp"]);
    if e.is_null() || hp <= 0 {
        return None;
    }
    let mut atk = s.atk.max(0);
    let mut armor = num(&e["def"]);
    if special(e, 3) {
        armor = armor.max(atk - 1);
    }
    if s.has("skill") {
        atk *= 2;
    }
    if (s.item("cross") > 0 && matches!(id, "zombie" | "zombieKnight" | "vampire"))
        || (s.item("knife") > 0 && id == "magicDragon")
    {
        atk *= 2;
    }
    let hit = atk - armor;
    if hit <= 0 {
        return None;
    }
    let mut per_hit = num(&e["atk"]);
    if !special(e, 2) {
        per_hit = (per_hit - s.def.max(0)).max(0);
    }
    if special(e, 6) {
        per_hit *= e["n"].as_i64().unwrap_or(4);
    }
    let counter = if special(e, 8) {
        let rate = e["atkValue"]
            .as_f64()
            .unwrap_or_else(|| d.meta["values"]["counterAttack"].as_f64().unwrap_or(0.1));
        (rate * atk as f64).floor() as i64
    } else {
        0
    };
    // The killing blow draws no regular retaliation. 32F and 40F temporarily
    // give the attackers special 1 (a strike before the hero's first turn).
    let replies = (hp - 1) / hit;
    Some((replies + i64::from(special(e, 1))) * per_hit + (replies + 1) * counter)
}

fn fail(s: &mut State, tip: impl Into<String>) -> bool {
    s.tip = tip.into();
    s.cue = "error".into();
    false
}

pub(crate) fn fight(s: &mut State, d: &Data, id: &str, x: i32, y: i32, forced: bool) -> bool {
    let raw = damage(s, d, id);
    if !forced {
        let Some(cost) = raw else {
            let name = s.enemy(d, id)["name"].as_str().unwrap_or(id);
            let tip = format!("{name}的防御太高，不可攻击");
            return fail(s, tip);
        };
        if cost >= s.hp {
            return fail(s, "你的生命太低了，进攻（进入）这个地方会导致死亡!!!");
        }
    }
    let cost = raw.map(|v| if s.has("addhp") { -v } else { v });
    let Some(cost) = cost.filter(|&v| v < s.hp) else {
        s.hp = 0;
        s.music = "GameOver".into();
        s.end = Some("战斗失败".into());
        return false;
    };
    s.hp -= cost;
    after_battle(s, d, id, x, y);
    true
}

fn remove(s: &mut State, d: &Data, field: &str, x: i32, y: i32) {
    s.set_tile(s.f, x, y, 0);
    s.disable(s.f, x, y, true);
    let actions = &d.floors[s.f][field][format!("{x},{y}")];
    if !actions.is_null() {
        events::push(s, actions, x, y);
    }
}

/// Also called directly for the 32F Flash event (HP already set to zero).
pub(crate) fn after_battle(s: &mut State, d: &Data, id: &str, x: i32, y: i32) {
    let e = s.enemy(d, id);
    let name = e["name"].as_str().unwrap_or(id);
    let money = if s.has("curse") {
        0
    } else {
        num(&e["money"]) * if s.item("coin") > 0 { 2 } else { 1 }
    };
    let effects = [12, 13, 14].map(|n| special(e, n));
    s.tip = format!("{name} 被打败了，你获得了 {money} 金币");
    s.money += money;
    s.cue = "attack".into();
    for (active, flag) in effects.into_iter().zip(["poison", "weak", "curse"]) {
        if active && !s.has(flag) {
            if flag == "weak" {
                let amount = num(&d.meta["values"]["weakValue"]);
                s.atk -= amount;
                s.def -= amount;
            }
            s.set_flag(flag, true);
        }
    }
    s.set_flag("对话能量", 0);
    if inside(x, y) {
        remove(s, d, "afterBattle", x, y);
    }
}

pub(crate) fn take(s: &mut State, d: &Data, id: &str, x: i32, y: i32) {
    let item = &d.items[id];
    let Some(name) = item["name"].as_str() else {
        return;
    };
    // The itemEffect scripts (not equip.value) define the permanent increments.
    let amount = num(&d.meta["values"][id]) * d.ratio(s.f);
    match id {
        "redGem" => s.atk += amount,
        "blueGem" => s.def += amount,
        "redPotion" | "bluePotion" | "yellowPotion" | "greenPotion" => s.hp += amount,
        _ if item["equip"].is_object() => {
            let bonus = match id {
                "sword1" | "shield1" => 10,
                "sword2" | "shield2" => 20,
                "sword3" | "shield3" => 40,
                "sword4" | "shield4" => 50,
                "sword5" | "shield5" => 100,
                _ => 0,
            };
            if id.starts_with("sword") {
                s.atk += bonus;
                s.set_flag("nowWeapon", id);
            } else {
                s.def += bonus;
                s.set_flag("nowShield", id);
                if id == "shield5" {
                    s.set_flag("魔法免疫", true);
                }
            }
        }
        "centerFly3" => s.give("centerFly", 3),
        "pack" => s.money += 500,
        _ if item["cls"] == "constants" && s.item(id) > 0 => (),
        _ => s.give(id, 1),
    }
    s.tip = match id {
        "redGem" => format!("你的攻击力增加 {amount} 点"),
        "blueGem" => format!("你的防御力增加 {amount} 点"),
        "redPotion" | "bluePotion" => format!("你的生命增加了 {amount} 点"),
        _ => item["itemEffectTip"]
            .as_str()
            .map(str::to_owned)
            .unwrap_or_else(|| format!("你得到了 {name}")),
    };
    s.cue = "item".into();
    if inside(x, y) {
        remove(s, d, "afterGetItem", x, y);
    }
}

/// As in getBlock(), an active event on an otherwise blank tile occupies it.
fn occupied(s: &State, d: &Data, f: usize, x: i32, y: i32) -> bool {
    if s.tile(f, x, y) != 0 {
        return true;
    }
    if s.disabled(f, x, y) || s.detached(f, x, y) {
        return false;
    }
    let pos = format!("{x},{y}");
    ["events", "changeFloor"]
        .iter()
        .any(|&k| !d.floors[f][k][&pos].is_null())
}

fn bomb(s: &mut State, d: &Data) {
    let mut money = 0;
    // push prepends. Remove all targets before any of their scripts can run.
    for (dx, dy) in SCAN.into_iter().rev() {
        let (x, y) = (s.x + dx, s.y + dy);
        let tile = s.tile(s.f, x, y);
        if !d.class(tile).starts_with("enemy") {
            continue;
        }
        let event = &d.floors[s.f]["events"][format!("{x},{y}")];
        if !s.detached(s.f, x, y) && event["trigger"] == "action" {
            continue;
        }
        let e = s.enemy(d, d.id(tile));
        if num(&e["hp"]) >= 500 {
            continue;
        }
        // Unlike battle, this awards base gold only, even with the lucky coin.
        money += num(&e["money"]);
        remove(s, d, "afterBattle", x, y);
    }
    s.money += money;
    s.tip = format!("炸弹使用成功，你获得了 {money} 金币");
    s.cue = "bomb".into();
}

pub(crate) fn use_item(s: &mut State, d: &Data, id: &str) -> bool {
    if !use_shortcut(s, d, id) {
        return false;
    }
    if num(s.flag("对话能量")) > 0 {
        s.set_flag("对话能量", num(s.flag("对话能量")) - 1);
    }
    true
}

// The original 1/2/4 key handlers use noRoute=true, preserving 对话能量.
pub(crate) fn use_shortcut(s: &mut State, d: &Data, id: &str) -> bool {
    let item = &d.items[id];
    let name = item["name"].as_str().unwrap_or(id);
    if s.item(id) <= 0 {
        return fail(s, format!("你没有{name}"));
    }
    s.tip = format!("{name}使用成功");
    match id {
        "superPotion" => {
            let hp = ((s.atk + s.def) as f64 * 0.74).round() as i64 * 10;
            s.hp += hp;
            s.tip = format!("使用圣水，增加 {hp} 生命");
            s.cue = "item".into();
        }
        "bomb" => bomb(s, d),
        "pickaxe" | "earthquake" | "bigKey" => {
            for y in 0..13 {
                for x in 0..13 {
                    if id == "pickaxe" && (s.x - x).abs() + (s.y - y).abs() != 1 {
                        continue;
                    }
                    let n = s.tile(s.f, x, y);
                    let target = if id == "bigKey" {
                        d.id(n) == "yellowDoor"
                    } else {
                        d.maps[n.to_string()]["canBreak"] == true
                    };
                    if target {
                        remove(s, d, "afterOpenDoor", x, y);
                    }
                }
            }
            s.cue = if id == "pickaxe" { "pickaxe" } else { "door" }.into();
        }
        "snow" => {
            let mut melted = false;
            for (dx, dy) in SCAN {
                let (x, y) = (s.x + dx, s.y + dy);
                if d.id(s.tile(s.f, x, y)) == "lava" {
                    s.set_tile(s.f, x, y, 0);
                    melted = true;
                }
            }
            if !melted {
                return fail(s, "当前无法使用冰魔法");
            }
            s.cue = "open_ui".into();
        }
        "centerFly" => {
            let (x, y) = (12 - s.x, 12 - s.y);
            let tile = s.tile(s.f, x, y);
            if tile != 0 && tile != 17 && d.id(tile) != "none" {
                return fail(s, "中心对称位置有东西");
            }
            (s.x, s.y) = (x, y);
            s.set_flag("talking", 0);
            s.cue = "centerFly".into();
        }
        "upFly" | "downFly" => {
            let up = id == "upFly";
            if up && s.f >= 49 {
                return fail(s, "你已在最高层");
            }
            if !up && s.f == 0 {
                return fail(s, "你已在地下室");
            }
            let f = if up { s.f + 1 } else { s.f - 1 };
            if occupied(s, d, f, s.x, s.y) {
                return fail(
                    s,
                    if up {
                        "上一层此位置有东西"
                    } else {
                        "下一层此位置有东西"
                    },
                );
            }
            let (x, y) = s.pos();
            movement::arrive(s, d, f, x, y);
        }
        _ => return fail(s, format!("当前无法使用{name}")),
    }
    if item["cls"] == "tools" {
        s.give(id, -1);
    }
    true
}

pub(crate) fn hazard(s: &State, d: &Data, x: i32, y: i32) -> i64 {
    hazard_at(s, d, s.f, x, y)
}

pub(crate) fn hazard_at(s: &State, d: &Data, f: usize, x: i32, y: i32) -> i64 {
    let mut cost = if d.id(s.tile(f, x, y)) == "lavaNet" && s.item("amulet") == 0 {
        num(&d.meta["values"]["lavaDamage"])
    } else {
        0
    };
    if s.has("魔法免疫") {
        return cost;
    }
    // All wizards in this tower reach one orthogonal square. Follow map row
    // order: only the first flanking pair halves the HP left at that point.
    let mut flanked = false;
    for (dx, dy) in [(0, -1), (-1, 0), (1, 0), (0, 1)] {
        let n = s.tile(f, x + dx, y + dy);
        if !d.class(n).starts_with("enemy") {
            continue;
        }
        let e = s.enemy(d, d.id(n));
        if (special(e, 15) && !s.has("no_zone")) || (special(e, 18) && !s.has("no_repulse")) {
            cost += num(&e["value"]);
        }
        if !flanked
            && (dx < 0 || dy < 0)
            && special(e, 16)
            && !s.has("no_betweenAttack")
            && n == s.tile(f, x - dx, y - dy)
        {
            cost += (s.hp - cost).max(0) / 2;
            flanked = true;
        }
    }
    cost
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn tower() -> (Data, State) {
        let d = Data::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap();
        let s = State::new(&d);
        (d, s)
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn healing_mode_still_checks_raw_cost() {
        let (d, mut s) = tower();
        (s.atk, s.def, s.hp) = (70, 70, 45);
        s.set_flag("addhp", 1);
        s.give("coin", 1);
        assert_eq!(damage(&s, &d, "zombie"), Some(45));
        assert!(!fight(&mut s, &d, "zombie", -1, -1, false));
        s.give("cross", 1);
        assert!(fight(&mut s, &d, "zombie", -1, -1, false));
        assert_eq!((s.hp, s.money), (60, 36));
        let mut knight = d.enemies["yellowKnight"].clone();
        knight["special"] = 1.into();
        s.enemies.insert("yellowKnight".into(), knight);
        assert!(fight(&mut s, &d, "yellowKnight", -1, -1, true));
        assert_eq!(s.hp, 60 + 6 * 80);
        assert!(!fight(&mut s, &d, "magicDragon", -1, -1, true));
        assert!(s.end.is_some());
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn shield_and_dragon_knife() {
        let (d, mut s) = tower();
        s.f = 0;
        s.hp = 999;
        s.set_flag("魔法免疫", false);
        for (dx, dy) in SCAN {
            s.set_tile(0, 4 + dx, 4 + dy, d.num("whiteKing"));
        }
        assert_eq!(hazard(&s, &d, 4, 4), 499);
        s.set_tile(0, 4, 3, d.num("brownWizard"));
        s.set_tile(0, 4, 5, d.num("redWizard"));
        assert_eq!(hazard(&s, &d, 4, 4), 100 + 449 + 200);
        take(&mut s, &d, "shield5", -1, -1);
        assert_eq!(hazard(&s, &d, 4, 4), 0);
        take(&mut s, &d, "sword4", -1, -1);
        assert_eq!((s.atk, s.def), (150, 200));
        assert_eq!(damage(&s, &d, "magicDragon"), None);
        s.give("knife", 1);
        assert_eq!(damage(&s, &d, "magicDragon"), Some(29 * 400));
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn bomb_opens_32f_door_without_doubling_gold() {
        let (d, mut s) = tower();
        (s.f, s.x, s.y) = (32, 2, 10);
        s.set_tile(32, 2, 11, d.num("magicDragon"));
        s.give("coin", 1);
        s.give("bomb", 1);
        assert!(use_item(&mut s, &d, "bomb"));
        assert_eq!((s.money, s.item("bomb")), (100, 0));
        assert_eq!(s.tile(32, 2, 11), d.num("magicDragon"));
        assert_ne!(s.tile(32, 2, 9), 0);
        events::run(&mut s, &d);
        assert_eq!(s.tile(32, 2, 9), 0);
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn teleports_do_not_skip_49f_event_or_spend_on_failure() {
        let (d, mut s) = tower();
        (s.f, s.x, s.y) = (50, 6, 6);
        s.give("downFly", 1);
        assert!(!use_item(&mut s, &d, "downFly"));
        s.x = 5;
        assert!(use_item(&mut s, &d, "downFly"));
        assert_eq!((s.f, s.pos()), (49, (5, 6)));
        s.give("upFly", 1);
        assert!(!use_item(&mut s, &d, "upFly"));
        assert_eq!(s.item("upFly"), 1);
        take(&mut s, &d, "centerFly3", -1, -1);
        assert!(use_item(&mut s, &d, "centerFly"));
        assert_eq!((s.pos(), s.item("centerFly")), ((7, 6), 2));
    }

    #[test]
    #[ignore = "requires imported 51.zip"]
    fn tools_distinguish_breakable_walls_and_permanent_ice() {
        let (d, mut s) = tower();
        (s.f, s.x, s.y) = (0, 4, 4);
        for (x, y, n) in [(3, 4, 1), (5, 4, 2), (4, 3, 3), (4, 5, 5), (3, 3, 1)] {
            s.set_tile(0, x, y, n);
        }
        s.set_flag("对话能量", 2);
        for id in ["pickaxe", "earthquake", "snow", "superPotion"] {
            s.give(id, 1);
        }
        assert!(use_shortcut(&mut s, &d, "pickaxe"));
        assert_eq!(num(s.flag("对话能量")), 2);
        assert_eq!(
            (s.tile(0, 3, 4), s.tile(0, 5, 4), s.tile(0, 3, 3)),
            (0, 0, 1)
        );
        assert!(use_item(&mut s, &d, "earthquake"));
        assert_eq!((s.tile(0, 4, 3), s.tile(0, 3, 3)), (3, 0));
        assert!(use_item(&mut s, &d, "snow"));
        assert_eq!((s.tile(0, 4, 5), s.item("snow")), (0, 1));
        s.hp = 0;
        assert!(use_item(&mut s, &d, "superPotion"));
        assert_eq!(s.hp, 1480);
    }
}
