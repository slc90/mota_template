use crate::Inventory;
use bevy::prelude::*;
use mota_ailments::effective;
use mota_attributes::{Attack, Defense, Shield};
use mota_items::{Gear, Slot};
use std::collections::BTreeMap;

/// 勇士已穿戴的装备，与背包和永久属性分开保存。
#[derive(Component, Clone, Default, Reflect, serde::Serialize, serde::Deserialize)]
#[reflect(Component)]
pub struct Equipped(BTreeMap<Slot, Gear>);

/// 计入装备和衰弱后用于战斗与显示的数值。
#[derive(Clone, Copy)]
pub struct EffectiveStats {
    /// 实际攻击。
    pub attack: u32,
    /// 实际防御。
    pub defense: u32,
    /// 每场战斗开始时的护盾。
    pub shield: u32,
}

/// 一次穿戴、替换或卸下。穿戴部位由装备本身决定。
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum GearChange {
    /// 从背包取出一件装备，换下同部位的原装备。
    Wear(Gear),
    /// 卸下该部位的装备。
    Remove(Slot),
}

impl GearChange {
    fn swap(self, equipped: &mut Equipped) -> Option<Gear> {
        match self {
            Self::Wear(item) => equipped.0.insert(item.slot(), item),
            Self::Remove(slot) => equipped.0.remove(&slot),
        }
    }

    /// 只对穿戴状态的副本进行同一次替换，保留勇士原有属性和背包。
    pub fn preview(self, hero: EntityRef) -> EffectiveStats {
        let mut next = hero.components::<&Equipped>().clone();
        self.swap(&mut next);
        next.stats(hero)
    }

    /// 把穿戴和背包中的装备互换，空部位不能卸下。
    pub fn apply(self, equipped: &mut Equipped, bag: &mut Inventory) -> Result {
        if let Self::Wear(item) = self {
            let count = bag.gear.get_mut(&item).ok_or("背包中没有这件装备")?;
            *count -= 1;
            if *count == 0 {
                bag.gear.remove(&item);
            }
        }
        if let Some(old) = self.swap(equipped) {
            *bag.gear.entry(old).or_default() += 1;
        } else if matches!(self, Self::Remove(_)) {
            return Err("该部位没有装备".into());
        }
        Ok(())
    }
}

impl Equipped {
    /// 依次列出背包中适合这个部位的装备和可用的卸下操作。
    pub fn choices(&self, bag: &Inventory, slot: Slot) -> impl Iterator<Item = GearChange> {
        bag.gear
            .keys()
            .copied()
            .filter(move |item| item.slot() == slot)
            .map(GearChange::Wear)
            .chain(self.get(slot).map(|_| GearChange::Remove(slot)))
    }

    /// 查看指定部位的装备。
    pub fn get(&self, slot: Slot) -> Option<Gear> {
        self.0.get(&slot).copied()
    }

    /// 永久属性与装备加成相加后，再对攻防计算衰弱。
    pub fn stats(&self, hero: EntityRef) -> EffectiveStats {
        let (attack, defense, shield) = hero.components::<(&Attack, &Defense, &Shield)>();
        let mut stats = EffectiveStats {
            attack: attack.0,
            defense: defense.0,
            shield: shield.0,
        };
        for gear in self.0.values() {
            let bonus = gear.bonus();
            stats.attack += bonus.attack;
            stats.defense += bonus.defense;
            stats.shield += bonus.shield;
        }
        let weakness = hero.get();
        stats.attack = effective(stats.attack, weakness);
        stats.defense = effective(stats.defense, weakness);
        stats
    }
}
