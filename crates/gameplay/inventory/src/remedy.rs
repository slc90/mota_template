use crate::Inventory;
use bevy::prelude::*;
use mota_ailments::{Curse, Poison, Slowness, Weakness};
use mota_items::Remedy;

/// 勇士当前可以使用的一份解药。
pub struct Treatment {
    kind: Remedy,
    remaining: u32,
    cure: fn(&mut EntityWorldMut),
}

impl Treatment {
    /// 物品详情和实际用药共用此判定。只有持有解药并且受到对应异常时才能使用。
    pub fn prepare(hero: EntityRef, kind: Remedy) -> Option<Self> {
        match kind {
            Remedy::Poison => Self::for_status::<Poison>(hero, kind),
            Remedy::Weakness => Self::for_status::<Weakness>(hero, kind),
            Remedy::Slowness => Self::for_status::<Slowness>(hero, kind),
            Remedy::Curse => Self::for_status::<Curse>(hero, kind),
        }
    }

    fn for_status<T: Component>(hero: EntityRef, kind: Remedy) -> Option<Self> {
        let &count = hero.components::<&Inventory>().remedies.get(&kind)?;
        hero.contains::<T>().then_some(Self {
            kind,
            remaining: count - 1,
            cure: |hero| {
                hero.remove::<T>();
            },
        })
    }

    /// 解除对应异常并扣除一份解药，用完后移除背包条目。
    pub fn apply(self, mut hero: EntityWorldMut) -> Result {
        let mut bag = hero.get_mut::<Inventory>().ok_or("勇士缺少背包")?;
        if self.remaining == 0 {
            bag.remedies.remove(&self.kind);
        } else {
            bag.remedies.insert(self.kind, self.remaining);
        }
        (self.cure)(&mut hero);
        bevy::log::debug!(remedy = ?self.kind, "勇士使用解药");
        Ok(())
    }
}
