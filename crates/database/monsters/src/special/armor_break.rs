use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

const PERCENT: u128 = 90;

/// 破甲。
pub struct ArmorBreak;

impl SpecialAttribute for ArmorBreak {
    fn name(&self) -> &'static str {
        "破甲"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("战斗开始时追加勇士防御 {PERCENT}% 的伤害。")
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.opening += u128::from(hero.defense) * PERCENT / 100;
    }
}
