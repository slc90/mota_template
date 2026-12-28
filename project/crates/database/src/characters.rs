//! 角色对象。
use crate::atlases::HERO_ATLAS;
use crate::attributes::{Attack, Defense, Experience, Gold, Health, Level, Shield};
use bevy::prelude::*;
use mota_animation::Source;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_image::ImageInfo;
use mota_map::InteractiveLayer;
use mota_map_render::{Appearance, RenderOrder, SpriteSize};
use mota_project_images::characters::HERO;
use std::num::NonZeroU32;

/// 角色在地图上的朝向。
#[derive(Component, Default, Clone, Copy, Reflect, PartialEq, Eq, Debug)]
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

/// 每走一格所需的毫秒数。
#[derive(Component, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct StepDuration(pub NonZeroU32);

impl Facing {
    /// 以地图左下角为原点的单位方向。
    pub fn offset(self) -> IVec2 {
        match self {
            Self::Down => IVec2::NEG_Y,
            Self::Left => IVec2::NEG_X,
            Self::Right => IVec2::X,
            Self::Up => IVec2::Y,
        }
    }

    /// 顺时针转过直角。
    pub fn clockwise(self) -> Self {
        match self {
            Self::Down => Self::Left,
            Self::Left => Self::Up,
            Self::Up => Self::Right,
            Self::Right => Self::Down,
        }
    }
}

impl Hero {
    /// 状态栏固定使用的正面图。
    pub fn portrait() -> ImageInfo {
        Self::DEFINITION.image
    }

    /// 将行走进度映射到角色图集的一行，停下时取首帧。
    pub fn walking(facing: Facing, progress: f32) -> usize {
        let columns = HERO_ATLAS.layout.columns as usize;
        let column = ((progress * columns as f32) as usize).min(columns - 1);
        Self::standing(facing) + column
    }

    /// 按朝向取得地图站立帧。
    pub fn standing(facing: Facing) -> usize {
        match facing {
            Facing::Down => 0,
            Facing::Left => 4,
            Facing::Right => 8,
            Facing::Up => 12,
        }
    }
}

/// 角色的初始外观和属性。
pub struct CharacterDefinition {
    pub(crate) image: ImageInfo,
    pub(crate) duration: StepDuration,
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
            duration,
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
            template(move |_| Ok(duration))
            template(move |_| Ok(level))
            template(move |_| Ok(health))
            template(move |_| Ok(attack))
            template(move |_| Ok(defense))
            template(move |_| Ok(shield))
            template(move |_| Ok(experience))
            template(move |_| Ok(gold))
            template(move |_| Ok(Appearance(Source::Atlas(HERO_ATLAS.frame(Hero::standing(Facing::Down))))))
            template(move |_| Ok(SpriteSize(Vec2::new(64.,66.))))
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
        duration: StepDuration(NonZeroU32::new(125).unwrap()),
        level: Level(1),
        health: Health(100),
        attack: Attack(10),
        defense: Defense(0),
        shield: Shield(0),
        experience: Experience(0),
        gold: Gold(0),
    };
}
