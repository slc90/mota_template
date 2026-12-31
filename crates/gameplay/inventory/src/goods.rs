use crate::Inventory;
use mota_attributes::{Defense, Health};
use mota_items::Effect;
use std::collections::BTreeMap;

impl Inventory {
    /// 取得一件道具。拾取和购买共用同一套入包与即时生效规则。
    pub fn receive(&mut self, effect: Effect, health: &mut Health, defense: &mut Defense) {
        match effect {
            Effect::Tool(k) => *self.tools.entry(k).or_default() += 1,
            Effect::Gear(k) => *self.gear.entry(k).or_default() += 1,
            Effect::Remedy(k) => *self.remedies.entry(k).or_default() += 1,
            Effect::Treasure(k) => *self.treasures.entry(k).or_default() += 1,
            Effect::Teleporter => self.teleporter += 1,
            Effect::UnlockYellowDoor => self.yellow_keys += 1,
            Effect::Health(n) => health.0 += n,
            Effect::Defense(n) => defense.0 += n,
        }
    }

    /// 背包中可供出售的数量，立即生效的道具没有持有数量。
    pub fn count(&self, effect: Effect) -> Option<u32> {
        Some(match effect {
            Effect::Tool(k) => *self.tools.get(&k).unwrap_or(&0),
            Effect::Gear(k) => *self.gear.get(&k).unwrap_or(&0),
            Effect::Remedy(k) => *self.remedies.get(&k).unwrap_or(&0),
            Effect::Treasure(k) => *self.treasures.get(&k).unwrap_or(&0),
            Effect::Teleporter => self.teleporter,
            Effect::UnlockYellowDoor => self.yellow_keys,
            Effect::Health(_) | Effect::Defense(_) => return None,
        })
    }

    /// 取出已选定的一件在包物品，最后一件取出后移除该条目。
    pub fn take_one(&mut self, effect: Effect) -> bevy::prelude::Result {
        match effect {
            Effect::Tool(k) => take(&mut self.tools, k)?,
            Effect::Gear(k) => take(&mut self.gear, k)?,
            Effect::Remedy(k) => take(&mut self.remedies, k)?,
            Effect::Treasure(k) => take(&mut self.treasures, k)?,
            Effect::Teleporter => self.teleporter -= 1,
            Effect::UnlockYellowDoor => self.yellow_keys -= 1,
            Effect::Health(_) | Effect::Defense(_) => return Err("即时道具不会进入背包".into()),
        }
        Ok(())
    }
}

fn take<K: Ord>(items: &mut BTreeMap<K, u32>, kind: K) -> bevy::prelude::Result {
    let count = items.get_mut(&kind).ok_or("背包中没有选中的物品")?;
    *count -= 1;
    if *count == 0 {
        items.remove(&kind);
    }
    Ok(())
}
