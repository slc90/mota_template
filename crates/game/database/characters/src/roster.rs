use crate::{CharacterDefinition, LevelUp, StepDuration};
use bevy::prelude::*;
use mota_animation::{Animation, HeroWalk};
use mota_atlas::HERO_ATLAS;
use mota_attributes::{Attack, Defense, Experience, Gold, Health, Level, Shield};
use mota_image::characters::HERO;
use mota_object::DatabaseObject;
use std::num::NonZeroU32;

const DEFAULT_STEP: StepDuration = StepDuration(NonZeroU32::new(125).unwrap());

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

// 每个可操作角色只登记一次。数据库浏览和开发调试使用同一组类型。
macro_rules! roster {
    ($($(#[$doc:meta])* $name:ident => $def:expr,)+) => {
        $(
            $(#[$doc])*
            #[derive(Component, Default, Clone, Copy, Reflect)]
            #[reflect(Component)]
            pub struct $name;

            impl DatabaseObject for $name {
                type Definition = CharacterDefinition;
                const DEFINITION: CharacterDefinition = $def;
            }
        )+

        /// 按制作者指定的顺序提供角色定义。
        pub fn characters() -> impl Iterator<Item = CharacterDefinition> {
            [$($name::DEFINITION,)+].into_iter()
        }

        /// 向开发环境注册本塔角色标记。
        pub fn register_characters(app: &mut App) {
            $(app.register_type::<$name>();)+
        }
    };
}

roster! {
    /// 勇士的初始角色定义。
    Warrior => CharacterDefinition {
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
    },
    /// 在塔中与勇士同行的女子。
    Maiden => CharacterDefinition {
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
    },
}

/// 角色共用同一份四向行走动画时只展示一次。
pub fn walk_animations() -> impl Iterator<Item = Animation> {
    let mut seen = std::collections::HashSet::new();
    characters()
        .map(|character| character.walk)
        .filter(move |walk| seen.insert(std::ptr::from_ref(*walk)))
        .flat_map(|walk| {
            [
                walk.down.clip(),
                walk.left.clip(),
                walk.right.clip(),
                walk.up.clip(),
            ]
        })
}
