use crate::definition::*;
use crate::special::{Combo, DemonDragon, FirstStrike, SpecialAttribute};
use bevy::prelude::*;
use mota_atlas::DRAGON_ATLAS;
use mota_attributes::{Attack, Defense, Health};
use mota_object::DatabaseObject;

/// 首领不受炸弹、圣锤和神者之剑影响。
#[derive(Component, Default, Clone, Copy)]
pub struct Boss;

/// 红龙，占据九格。
#[derive(Component, Default, Clone, Copy)]
#[require(Boss)]
pub struct Dragon;

impl DatabaseObject for Dragon {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = MonsterDefinition {
        name: DRAGON_ATLAS.image.name,
        following: &[],
        first: MonsterPhase {
            info: Some(MonsterInfo {
                description: Some("红龙的身躯占据九格。只有触碰指定方格才会触发战斗。"),
                specials: &[&DemonDragon],
            }),
            idle: None,
            appearance: DRAGON_ATLAS.frame(0),
            health: Health(1200),
            attack: Attack(150),
            defense: Defense(80),
        },
        reward: Reward {
            gold: 100,
            experience: 80,
        },
        footprint: Footprint::new(3, 3, UVec2::new(1, 0)),
    };
}

/// 主塔一楼守卫封印的五阶段红龙。
#[derive(Component, Default, Clone, Copy)]
#[require(Boss)]
pub struct SealDragon;

const fn phase(
    frame: usize,
    hp: u32,
    attack: u32,
    defense: u32,
    specials: &'static [&'static dyn SpecialAttribute],
) -> MonsterPhase {
    MonsterPhase {
        info: Some(MonsterInfo {
            description: Some("守护封印的红龙。每次战胜它，血条就会减少一格。"),
            specials,
        }),
        idle: None,
        appearance: DRAGON_ATLAS.frame(frame),
        health: Health(hp),
        attack: Attack(attack),
        defense: Defense(defense),
    }
}

impl DatabaseObject for SealDragon {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = MonsterDefinition {
        name: "封印红龙",
        first: phase(0, 12, 4, 1, &[&DemonDragon]),
        following: &[
            phase(1, 14, 5, 2, &[&DemonDragon]),
            phase(2, 16, 6, 2, &[&DemonDragon, &FirstStrike]),
            phase(3, 18, 7, 3, &[&DemonDragon, &FirstStrike]),
            phase(0, 21, 8, 3, &[&DemonDragon, &Combo(2)]),
        ],
        ..Dragon::DEFINITION
    };
}
