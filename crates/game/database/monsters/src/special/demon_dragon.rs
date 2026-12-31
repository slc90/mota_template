use super::{Combat, Opponent, SpecialAttribute};
use crate::MonsterInfo;

/// 魔龙受到屠龙匕首的额外伤害。
pub struct DemonDragon;

impl SpecialAttribute for DemonDragon {
    fn name(&self) -> &'static str {
        "魔龙"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "勇士持有屠龙匕首时，扣除防御后每击伤害翻倍。".into()
    }

    fn combat(&self, hero: &Opponent, combat: &mut Combat) {
        combat.double_hero_damage |= hero.dragon_dagger;
    }
}
