use crate::definition::*;
use bevy::prelude::*;
use mota_atlas::DRAGON_ATLAS;
use mota_attributes::{Attack, Defense, Health};
use mota_object::DatabaseObject;

/// 红龙，占据九格。
#[derive(Component, Default, Clone, Copy)]
pub struct Dragon;

impl DatabaseObject for Dragon {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = MonsterDefinition {
        name: DRAGON_ATLAS.image.name,
        following: &[],
        first: MonsterPhase {
            info: Some(MonsterInfo {
                description: Some("红龙的身躯占据九格。只有触碰指定方格才会触发战斗。"),
                specials: &[],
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
