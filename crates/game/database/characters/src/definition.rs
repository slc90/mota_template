//! 角色对象。
use bevy::prelude::*;
use mota_animation::HeroWalk;
use mota_animation::Source;
use mota_appearance::{Appearance, RenderOrder, SpriteSize};
use mota_atlas::HERO_ATLAS;
use mota_attributes::{Attack, Defense, Experience, Gold, Health, Level, Shield};
use mota_image::ImageInfo;
use mota_image::characters::HERO;
use mota_object::InteractiveLayer;
use mota_object::{DatabaseObject, ObjectDefinition};
use std::num::NonZeroU32;

/// 角色在地图上的朝向。
#[derive(
    serde::Serialize,
    serde::Deserialize,
    Component,
    Default,
    Clone,
    Copy,
    Reflect,
    PartialEq,
    Eq,
    Debug,
)]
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

impl mota_object::PlacementMarker for Facing {}

const DEFAULT_STEP: StepDuration = StepDuration(NonZeroU32::new(125).unwrap());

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

impl CharacterDefinition {
    /// 将行走进度映射到等时长的四向行走序列。
    pub fn sequence_index(&self, progress: f32) -> usize {
        let len = self.walk.down.frames.len();
        ((progress * len as f32) as usize).min(len - 1)
    }

    /// 按朝向和序列位置取出地图帧，停步时使用首帧。
    pub fn frame(&self, facing: Facing, index: usize) -> usize {
        let walk = self.walk;
        let cycle = match facing {
            Facing::Down => &walk.down,
            Facing::Left => &walk.left,
            Facing::Right => &walk.right,
            Facing::Up => &walk.up,
        };
        cycle.frames[index].content
    }
}

/// 勇士的行走动画与每格耗时共用同一参数。
pub static HERO_WALK: HeroWalk = mota_animation::hero_walk(
    HERO_ATLAS,
    [
        "勇士向下行走",
        "勇士向左行走",
        "勇士向右行走",
        "勇士向上行走",
    ],
    DEFAULT_STEP.0.get(),
);

/// 女子的四向行走动画。
pub static MAIDEN_WALK: HeroWalk = mota_animation::hero_walk(
    mota_atlas::MAIDEN_ATLAS,
    [
        "女子向下行走",
        "女子向左行走",
        "女子向右行走",
        "女子向上行走",
    ],
    DEFAULT_STEP.0.get(),
);

/// 升一级所需的累计经验与该级的固定奖励。
pub struct LevelUp {
    /// 累计经验门槛。
    pub required: Experience,
    /// 生命增量。
    pub health: Health,
    /// 基础攻击增量。
    pub attack: Attack,
    /// 基础防御增量。
    pub defense: Defense,
    /// 护盾增量。
    pub shield: Shield,
}

/// 角色的初始外观、属性与成长规则。
#[derive(Component, Clone, Copy)]
pub struct CharacterDefinition {
    /// 游戏中显示的姓名。
    pub name: &'static str,
    /// 正面图片。
    pub image: ImageInfo,
    walk: &'static HeroWalk,
    /// 每格耗时。
    pub duration: StepDuration,
    /// 初始等级。
    pub level: Level,
    /// 从初始等级的下一级起按顺序填写，空表表示不升级。
    pub level_ups: &'static [LevelUp],
    /// 初始技能和能量规则。
    pub skills: crate::SkillSet,
    /// 初始生命。
    pub health: Health,
    /// 初始攻击。
    pub attack: Attack,
    /// 初始防御。
    pub defense: Defense,
    /// 初始护盾。
    pub shield: Shield,
    /// 初始经验。
    pub experience: Experience,
    /// 初始金币。
    pub gold: Gold,
}

impl CharacterDefinition {
    /// 按升级顺序给出目标等级和对应的成长规则。
    pub fn progression(&self) -> impl Iterator<Item = (Level, &'static LevelUp)> {
        (self.level.0..).skip(1).map(Level).zip(self.level_ups)
    }
}

impl ObjectDefinition for CharacterDefinition {
    fn scene(self) -> impl Scene {
        let Self {
            name,
            walk,
            duration,
            level,
            health,
            attack,
            defense,
            shield,
            experience,
            gold,
            ..
        } = self;
        bsn! {
            Name({name}) InteractiveLayer RenderOrder::Normal(30)
            template(move |_| Ok(self))
            template(move |_| Ok(duration))
            template(move |_| Ok(level))
            template(move |_| Ok(health))
            template(move |_| Ok(attack))
            template(move |_| Ok(defense))
            template(move |_| Ok(shield))
            template(move |_| Ok(experience))
            template(move |_| Ok(gold))
            template(move |_| Ok(Appearance(Source::Atlas(walk.down.atlas().frame(walk.down.frames[0].content)))))
            template(move |_| Ok(SpriteSize(Vec2::new(64.,66.))))
        }
    }
}

/// 当前由玩家操控的角色，开局时只在一名勇士身上放置。
#[derive(serde::Serialize, serde::Deserialize, Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Hero;

impl mota_object::PlacementMarker for Hero {}

/// 勇士的初始角色定义。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Warrior;

impl DatabaseObject for Warrior {
    type Definition = CharacterDefinition;
    const DEFINITION: CharacterDefinition = CharacterDefinition {
        name: "勇士",
        image: HERO,
        walk: &HERO_WALK,
        duration: DEFAULT_STEP,
        level: Level(1),
        skills: crate::SkillSet {
            active: &[crate::ActiveSkill::DoubleSlash, crate::ActiveSkill::Barrier],
            passive: &[crate::PassiveSkill::Ward],
            initial: 5,
            capacity: 5,
            recovery: 1,
        },
        level_ups: &[
            LevelUp {
                required: Experience(10),
                health: Health(0),
                attack: Attack(2),
                defense: Defense(0),
                shield: Shield(0),
            },
            LevelUp {
                required: Experience(25),
                health: Health(0),
                attack: Attack(0),
                defense: Defense(3),
                shield: Shield(0),
            },
        ],
        health: Health(100),
        attack: Attack(10),
        defense: Defense(0),
        shield: Shield(0),
        experience: Experience(0),
        gold: Gold(0),
    };
}

/// 在塔中与勇士同行的女子。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Maiden;

impl DatabaseObject for Maiden {
    type Definition = CharacterDefinition;
    const DEFINITION: CharacterDefinition = CharacterDefinition {
        name: "女子",
        image: mota_image::characters::MAIDEN,
        walk: &MAIDEN_WALK,
        health: Health(80),
        attack: Attack(12),
        defense: Defense(2),
        skills: crate::SkillSet {
            active: &[crate::ActiveSkill::Barrier],
            passive: &[],
            initial: 3,
            capacity: 3,
            recovery: 1,
        },
        ..Warrior::DEFINITION
    };
}
