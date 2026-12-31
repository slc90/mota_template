use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 自爆。
pub struct Explode;

impl SpecialAttribute for Explode {
    fn name(&self) -> &'static str {
        "自爆"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "战胜后勇士只剩 1 点生命。".into()
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.min_loss = combat
            .min_loss
            .max(u128::from(hero.health.saturating_sub(1)));
    }
}
