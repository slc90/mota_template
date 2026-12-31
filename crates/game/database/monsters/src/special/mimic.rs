use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 模仿。
pub struct Mimic;

impl SpecialAttribute for Mimic {
    fn name(&self) -> &'static str {
        "模仿"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "攻击和防御与勇士相同。".into()
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.attack = Some(hero.reactive_attack);
        combat.defense = Some(hero.defense);
    }
}
