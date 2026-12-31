use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

const MULTIPLIER: u128 = 3;

/// 净化。
pub struct Purge;

impl SpecialAttribute for Purge {
    fn name(&self) -> &'static str {
        "净化"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("战斗开始时追加勇士护盾 {MULTIPLIER} 倍的伤害。")
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.opening += u128::from(hero.shield) * MULTIPLIER;
    }
}
