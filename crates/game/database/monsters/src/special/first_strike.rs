use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 先攻。
pub struct FirstStrike;

impl SpecialAttribute for FirstStrike {
    fn name(&self) -> &'static str {
        "先攻"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "在勇士出手前先攻击一回合。".into()
    }

    fn combat(&self, _hero: &Opponent, combat: &mut Combat) {
        combat.extra_rounds += 1;
    }
}
