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

impl Equipped {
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
