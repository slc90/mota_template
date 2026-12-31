use bevy::prelude::*;
use mota_characters::{ActiveSkill, PassiveSkill, SkillEffect, SkillSet};

use serde::{Deserialize, Serialize};

/// 勇士掌握的技能、下一场战斗的选择与剩余能量。
#[derive(Component, Clone, PartialEq, Eq, Reflect, Serialize, Deserialize)]
#[reflect(Component)]
pub struct BattleSkills {
    energy: u32,
    capacity: u32,
    recovery: u32,
    active: Vec<(ActiveSkill, bool)>,
    passive: Vec<PassiveSkill>,
}

impl From<SkillSet> for BattleSkills {
    fn from(set: SkillSet) -> Self {
        Self {
            capacity: set.capacity,
            recovery: set.recovery,
            energy: set.initial.min(set.capacity),
            active: set.active.iter().map(|&skill| (skill, false)).collect(),
            passive: set.passive.to_vec(),
        }
    }
}

impl BattleSkills {
    /// 当前能量和上限。
    pub fn energy(&self) -> (u32, u32) {
        (self.energy, self.capacity)
    }

    /// 按快捷键顺序列出主动技能及开关状态。
    pub fn active(&self) -> &[(ActiveSkill, bool)] {
        &self.active
    }

    /// 按展示顺序列出常驻的被动技能。
    pub fn passive(&self) -> &[PassiveSkill] {
        &self.passive
    }

    fn enabled(&self) -> impl Iterator<Item = ActiveSkill> + '_ {
        self.active
            .iter()
            .filter_map(|&(skill, on)| on.then_some(skill))
    }

    fn cost(&self) -> u32 {
        self.enabled().map(|skill| skill.info().cost).sum()
    }

    /// 切换已掌握的主动技能。能量不足时保持原样并返回 false。
    pub fn toggle(&mut self, skill: ActiveSkill) -> bool {
        let available = self.energy - self.cost();
        let Some((_, on)) = self.active.iter_mut().find(|(s, _)| *s == skill) else {
            return false;
        };
        if !*on && available < skill.info().cost {
            return false;
        }
        *on = !*on;
        true
    }

    /// 预估只读取效果，实际结算时才消费这次选择。
    pub(crate) fn effects(&self) -> Effects {
        let mut effects = Effects {
            multiplier: 1,
            shield: 0,
        };
        let active = self.enabled().map(|skill| skill.info().effect);
        let passive = self.passive.iter().map(|skill| skill.info().effect);
        for effect in active.chain(passive) {
            match effect {
                SkillEffect::AttackMultiplier(factor) => effects.multiplier *= factor,
                SkillEffect::Shield(points) => effects.shield += points,
            }
        }
        effects
    }

    pub(crate) fn finish(&mut self, victory: bool) {
        self.energy -= self.cost();
        for (_, on) in &mut self.active {
            *on = false;
        }
        if victory {
            self.energy = self.energy.saturating_add(self.recovery).min(self.capacity);
        }
    }
}

pub(crate) struct Effects {
    pub multiplier: u32,
    pub shield: u32,
}
