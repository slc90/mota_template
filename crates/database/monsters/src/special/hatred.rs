use super::{Combat, Opponent, SpecialAttribute, Victory};
use crate::MonsterInfo;

/// 仇恨。
pub struct Hatred;

impl SpecialAttribute for Hatred {
    fn name(&self) -> &'static str {
        "仇恨"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "额外扣除等同于仇恨值的生命，战胜后仇恨减半。".into()
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.direct += u128::from(hero.hatred);
    }

    fn victory(&self, changes: &mut Victory) {
        changes.hatred /= 2;
    }
}
