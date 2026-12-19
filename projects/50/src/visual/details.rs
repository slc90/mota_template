//! Map annotations enabled by the monster manual. Use gameplay predictions,
//! not a second set of combat rules, and evaluate each distinct kind only once.
use super::{Art, Data, HashMap, State, WHITE, position};
use crate::{book, combat};

fn number(n: i64) -> String {
    let plain = n.to_string();
    if plain.len() <= 5 {
        return plain;
    }
    for (scale, suffix) in [(1e4, 'w'), (1e8, 'e'), (1e12, 'z'), (1e16, 'j')] {
        let short = format!("{:.5}", n as f64 / scale);
        if short[..5].contains('.') {
            return format!("{}{suffix}", short[..4].trim_end_matches('.'));
        }
    }
    plain
}

fn damage_color(s: &State, cost: Option<i64>) -> u32 {
    match cost {
        None => 0xff2222,
        Some(n) if n >= s.hp => 0xff2222,
        Some(n) if n <= 0 || s.has("addhp") => 0x11ff11,
        Some(n) if i128::from(n) * 3 < i128::from(s.hp) => WHITE,
        Some(n) if i128::from(n) * 3 < i128::from(s.hp) * 2 => 0xffff00,
        _ => 0xff9933,
    }
}

fn bonus(s: &State, d: &Data, id: &str) -> Option<(i64, u32)> {
    let amount = d.meta["values"][id].as_i64().unwrap_or(0) * d.ratio(s.f);
    match id {
        "redGem" => Some((amount, 0xff7a7a)),
        "blueGem" => Some((amount, 0x00e6f1)),
        "redPotion" | "bluePotion" => Some((amount, 0xa4ff00)),
        _ if d.items[id]["equip"].is_object() => {
            // The original item's script does not always agree with equip.value.
            let mut preview = s.clone();
            combat::take(&mut preview, d, id, -1, -1);
            if preview.atk != s.atk {
                Some((preview.atk - s.atk, 0xff7a7a))
            } else {
                Some((preview.def - s.def, 0x00e6f1))
            }
        }
        _ => None,
    }
}

fn label(a: &mut Art, face: usize, x: i32, y: i32, color: u32, text: &str) {
    for (dx, dy) in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
        a.label(x + dx, y + dy - 10, 11, 0, face, text);
    }
    a.label(x, y - 10, 11, color, face, text);
}

pub(super) fn draw(a: &mut Art, s: &State, d: &Data, face: usize) {
    let enabled = |key| s.flag(key).is_null() || s.has(key);
    let detail = enabled("显示详细信息");
    let damage = enabled("displayEnemyDamage");
    let critical = enabled("displayCritical");
    let extra = enabled("displayExtraDamage");
    let mut enemies = HashMap::new();
    let mut items = HashMap::new();
    for y in 1..=11 {
        for x in 1..=11 {
            let (px, py) = position(x, y);
            let n = s.tile(s.f, x, y);
            let id = d.id(n);
            match d.class(n) {
                "enemys" if damage || critical || detail => {
                    let (cost, next, defense) = *enemies.entry(n).or_insert_with(|| {
                        let cost = combat::damage(s, d, id);
                        let next = if critical || detail {
                            book::critical(s, d, id)
                        } else {
                            None
                        };
                        let defense = if detail { book::defense(s, d, id) } else { 0 };
                        (cost, next, defense)
                    });
                    if damage {
                        let text = cost.map(number).unwrap_or_else(|| "???".into());
                        label(a, face, px + 1, py + 31, damage_color(s, cost), &text);
                    }
                    if critical {
                        let text = match next {
                            Some((gain, _)) => number(gain),
                            None if cost == Some(0) => "0".into(),
                            None => "?".into(),
                        };
                        label(a, face, px + 1, py + 21, WHITE, &text);
                    }
                    if detail {
                        label(a, face, px + 20, py + 10, 0x00e6f1, &number(defense));
                        label(
                            a,
                            face,
                            px + 20,
                            py + 20,
                            0xf9ff00,
                            &number(next.unwrap_or_default().1),
                        );
                    }
                }
                "items" => {
                    if let Some((amount, color)) =
                        *items.entry(n).or_insert_with(|| bonus(s, d, id))
                    {
                        label(a, face, px + 2, py + 30, color, &number(amount));
                    }
                }
                _ => (),
            }
            if extra {
                let cost = combat::hazard(s, d, x, y);
                if cost > 0 {
                    let text = number(cost);
                    let left = px + 16 - a.width(&text, 11, face) / 2;
                    label(a, face, left, py + 18, 0xffaa33, &text);
                }
            }
        }
    }
}
