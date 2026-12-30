use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 魔攻。
pub struct Magic;

impl SpecialAttribute for Magic {
    fn name(&self) -> &'static str {
        "魔攻"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "攻击无视勇士防御。".into()
    }

    fn combat(&self, _hero: &Opponent, combat: &mut Combat) {
        combat.ignore_defense = true;
    }
}
