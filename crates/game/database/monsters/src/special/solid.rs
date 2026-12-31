use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 坚固。
pub struct Solid;

impl SpecialAttribute for Solid {
    fn name(&self) -> &'static str {
        "坚固"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "防御至少为勇士攻击减 1。".into()
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.min_defense = combat.min_defense.max(hero.attack.saturating_sub(1));
    }
}
