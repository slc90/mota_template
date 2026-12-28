//! 角色对象。
use crate::animations::{HERO_WALK, HeroWalk};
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

pub(crate) const DEFAULT_STEP: StepDuration = StepDuration(NonZeroU32::new(125).unwrap());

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

    /// 将行走进度映射到等时长的四向行走序列。
    pub fn sequence_index(progress: f32) -> usize {
        let len = Self::DEFINITION.walk.down.frames.len();
        ((progress * len as f32) as usize).min(len - 1)
    }

    /// 按朝向和序列位置取出地图帧，停步时使用首帧。
    pub fn frame(facing: Facing, index: usize) -> usize {
        Self::DEFINITION.walk.get(facing).frames[index].content
    }
}

/// 角色的初始外观和属性。
pub struct CharacterDefinition {
    pub(crate) image: ImageInfo,
    pub(crate) walk: &'static HeroWalk,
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
            walk,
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
            template(move |_| Ok(Appearance(Source::Atlas(HERO_ATLAS.frame(walk.down.frames[0].content)))))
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
        walk: &HERO_WALK,
        duration: DEFAULT_STEP,
        level: Level(1),
        health: Health(100),
        attack: Attack(10),
        defense: Defense(0),
        shield: Shield(0),
        experience: Experience(0),
        gold: Gold(0),
    };
}
