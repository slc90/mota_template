use crate::{Effect, ItemDefinition, ItemEffect};
use bevy::prelude::*;
use mota_image::{ImageInfo, items::*};
use mota_object::DatabaseObject;

/// 按解除的异常状态区分解药，声明顺序也是背包中的显示顺序。
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Reflect,
    serde::Serialize,
    serde::Deserialize,
)]
pub enum Remedy {
    /// 解毒药。
    Poison,
    /// 解衰药水。
    Weakness,
    /// 解慢药水。
    Slowness,
    /// 解咒药水。
    Curse,
}

impl Remedy {
    /// 地图和背包共用的图标及名称。
    pub const fn image(self) -> ImageInfo {
        match self {
            Self::Poison => ANTIDOTE,
            Self::Weakness => WEAKNESS_CURE,
            Self::Slowness => SLOWNESS_CURE,
            Self::Curse => CURSE_CURE,
        }
    }

    /// 供物品详情与数据库查看页显示的用途。
    pub fn description(self) -> &'static str {
        match self {
            Self::Poison => "使用后解除全部层数的中毒。",
            Self::Weakness => "使用后解除全部层数的衰弱。",
            Self::Slowness => "使用后解除全部层数的迟缓。",
            Self::Curse => "使用后解除诅咒。",
        }
    }
}

macro_rules! remedy {
    ($item:ident, $kind:ident, $name:literal) => {
        #[doc = $name]
        #[derive(Component, Default, Clone, Copy)]
        #[require(mota_appearance::SpriteSize = mota_appearance::SpriteSize(Vec2::splat(64.)))]
        pub struct $item;

        impl DatabaseObject for $item {
            type Definition = ItemDefinition;
            const DEFINITION: ItemDefinition = ItemDefinition {
                image: Remedy::$kind.image(),
                effect: ItemEffect(Effect::Remedy(Remedy::$kind)),
            };
        }
    };
}

remedy!(Antidote, Poison, "解毒药");
remedy!(WeaknessCure, Weakness, "解衰药水");
remedy!(SlownessCure, Slowness, "解慢药水");
remedy!(CurseCure, Curse, "解咒药水");
