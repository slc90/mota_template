use crate::definition::*;
use bevy::prelude::*;
use mota_animation::SLIME_IDLE;
use mota_atlas::GREEN_SLIME_ATLAS;
use mota_attributes::{Attack, Defense, Health};
use mota_object::DatabaseObject;
const fn slime(name: &'static str, health: u32) -> MonsterDefinition {
    MonsterDefinition {
        name,
        info: None,
        idle: Some(SLIME_IDLE),
        appearance: GREEN_SLIME_ATLAS.frame(0),
        health: Health(health),
        attack: Attack(20),
        defense: Defense(5),
        reward: Reward {
            gold: 1,
            experience: 1,
        },
        footprint: Footprint::SINGLE,
    }
}

/// 普通绿头怪。
#[derive(Component, Default, Clone, Copy)]
pub struct GreenSlime;

impl DatabaseObject for GreenSlime {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = slime("普通绿头怪", 50);
}

/// 强壮绿头怪。
#[derive(Component, Default, Clone, Copy)]
pub struct SturdyGreenSlime;

impl DatabaseObject for SturdyGreenSlime {
    type Definition = MonsterDefinition;
    const DEFINITION: MonsterDefinition = slime("强壮绿头怪", 100);
}
