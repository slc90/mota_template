use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

const PERCENT: u128 = 10;

/// 反击。
pub struct Counter;

impl SpecialAttribute for Counter {
    fn name(&self) -> &'static str {
        "反击"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("每回合追加勇士攻击 {PERCENT}% 的伤害，无视防御。")
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.per_attack += u128::from(hero.reactive_attack) * PERCENT / 100;
    }
}
