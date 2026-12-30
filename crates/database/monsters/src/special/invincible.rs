use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 无敌。
pub struct Invincible;

impl SpecialAttribute for Invincible {
    fn name(&self) -> &'static str {
        "无敌"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "持有圣十字架才能击败。".into()
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.blocked |= !hero.holy_cross;
    }
}
