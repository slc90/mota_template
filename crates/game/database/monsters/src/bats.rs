use crate::definition::*;
use bevy::prelude::*;
use mota_atlas::BAT_ATLAS;
use mota_attributes::{Attack, Defense, Health};
use mota_object::DatabaseObject;

/// 小蝙蝠。
#[derive(Component, Default, Clone, Copy)]
pub struct Bat;

impl DatabaseObject for Bat {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = MonsterDefinition {
        name: BAT_ATLAS.image.name,
        following: &[],
        first: MonsterPhase {
            info: None,
            idle: None,
            appearance: BAT_ATLAS.frame(0),
            health: Health(80),
            attack: Attack(32),
            defense: Defense(8),
        },
        reward: Reward {
            gold: 3,
            experience: 2,
        },
        footprint: Footprint::SINGLE,
    };
}
