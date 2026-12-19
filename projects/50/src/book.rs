//! Monster manual predictions use the exact same damage routine as battles.
use crate::{
    combat,
    model::{Data, State},
};

/// First attack increment that removes at least one enemy hit. As in the
/// manual, an unpierceable enemy reports the first increment to pierce it.
pub fn critical(s: &State, d: &Data, id: &str) -> Option<(i64, i64)> {
    let cost = combat::damage(s, d, id);
    if cost == Some(0) {
        return None;
    }
    let enemy = s.enemy(d, id);
    let mut test = s.clone();
    let mut low = 0;
    let mut high = (enemy["hp"].as_i64()? + enemy["def"].as_i64()? + 1 - s.atk).max(1);
    let mut improved = |delta| {
        test.atk = s.atk + delta;
        combat::damage(&test, d, id).filter(|n| cost.is_none_or(|base| *n < base))
    };
    let mut after = improved(high)?;
    while low + 1 < high {
        let mid = low + (high - low) / 2;
        if let Some(n) = improved(mid) {
            high = mid;
            after = n;
        } else {
            low = mid;
        }
    }
    Some((high, cost.map_or(-after, |n| n - after)))
}

pub fn defense(s: &State, d: &Data, id: &str) -> i64 {
    let Some(cost) = combat::damage(s, d, id) else {
        return 0;
    };
    if cost == 0 {
        return 0;
    }
    let mut test = s.clone();
    test.def += 1;
    cost - combat::damage(&test, d, id).unwrap_or(cost)
}
