//! 角色对象。
use crate::attributes::{Attack, Defense, Experience, Gold, Health, Level, Shield};
use bevy::prelude::*;
use mota_animation::Source;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_image::ImageInfo;
use mota_map::InteractiveLayer;
use mota_map_render::{Appearance, RenderOrder};
use mota_project_images::characters::HERO;

/// 角色在地图上的朝向。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub enum Facing {
    /// 朝下。
    #[default]
    Down,
    /// 朝左。
    Left,
    /// 朝上。
    Up,
    /// 朝右。
    Right,
}
impl mota_map::PlacementMarker for Facing {}

/// 角色的初始外观和属性。
pub struct CharacterDefinition {
    pub(crate) image: ImageInfo,
    pub(crate) level: Level,
    pub(crate) health: Health,
    pub(crate) attack: Attack,
    pub(crate) defense: Defense,
    pub(crate) shield: Shield,
    pub(crate) experience: Experience,
    pub(crate) gold: Gold,
}

impl ObjectDefinition for CharacterDefinition {
    fn scene(self) -> impl Scene {
        let Self {
            image,
            level,
            health,
            attack,
            defense,
            shield,
            experience,
            gold,
        } = self;
        bsn! {
            Name({image.name}) InteractiveLayer RenderOrder::Normal(30)
            template(move |_| Ok(level))
            template(move |_| Ok(health))
            template(move |_| Ok(attack))
            template(move |_| Ok(defense))
            template(move |_| Ok(shield))
            template(move |_| Ok(experience))
            template(move |_| Ok(gold))
            template(move |_| Ok(Appearance(Source::Image(image))))
        }
    }
}

/// 勇士。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Hero;

impl DatabaseObject for Hero {
    type Definition = CharacterDefinition;
    const DEFINITION: CharacterDefinition = CharacterDefinition {
        image: HERO,
        level: Level(1),
        health: Health(100),
        attack: Attack(10),
        defense: Defense(0),
        shield: Shield(0),
        experience: Experience(0),
        gold: Gold(0),
    };
}
