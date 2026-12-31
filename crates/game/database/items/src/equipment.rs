use crate::{Effect, ItemDefinition, ItemEffect};
use bevy::prelude::*;
use mota_image::{ImageInfo, items::*};
use mota_object::DatabaseObject;

/// 本塔允许穿戴装备的位置。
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
pub enum Slot {
    /// 手持武器。
    Weapon,
    /// 盾牌。
    Shield,
}

impl Slot {
    /// 装备栏和菜单共用的部位顺序。
    pub const ALL: [Self; 2] = [Self::Weapon, Self::Shield];

    /// 部位名称。
    pub fn name(self) -> &'static str {
        match self {
            Self::Weapon => "武器",
            Self::Shield => "盾牌",
        }
    }
}

/// 单件装备在穿戴期间提供的固定加成。
#[derive(Clone, Copy, Default)]
pub struct Bonus {
    /// 攻击加成。
    pub attack: u32,
    /// 防御加成。
    pub defense: u32,
    /// 护盾加成。
    pub shield: u32,
}

impl std::fmt::Display for Bonus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut separator = "";
        for (label, value) in [
            ("攻击", self.attack),
            ("防御", self.defense),
            ("护盾", self.shield),
        ] {
            if value > 0 {
                write!(f, "{separator}{label} +{value}")?;
                separator = "　";
            }
        }
        Ok(())
    }
}

// 同一份声明生成地图对象及可保存在背包、穿戴状态与录像中的装备种类。
macro_rules! equipment {
    ($($item:ident($name:literal, $image:ident, $slot:ident, $bonus:expr)),+ $(,)?) => {
        /// 本塔的装备种类。
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Reflect, serde::Serialize, serde::Deserialize)]
        pub enum Gear {
            $(#[doc = $name] $item,)+
        }
        impl Gear {
            /// 按声明顺序提供同类道具的数据库条目。
            pub fn definitions() -> impl Iterator<Item = ItemDefinition> {
                [$($item::DEFINITION,)+].into_iter()
            }

            /// 地图、背包和装备栏共用的名称及图标。
            pub const fn image(self) -> ImageInfo {
                match self { $(Self::$item => $image,)+ }
            }
            /// 穿戴部位。
            pub const fn slot(self) -> Slot {
                match self { $(Self::$item => Slot::$slot,)+ }
            }
            /// 穿戴时提供的属性。
            pub fn bonus(self) -> Bonus {
                match self { $(Self::$item => $bonus,)+ }
            }
        }
        $(
            #[doc = $name]
            #[derive(Component, Default, Clone, Copy)]
            #[require(mota_appearance::SpriteSize = mota_appearance::SpriteSize(Vec2::splat(64.)))]
            pub struct $item;
            impl DatabaseObject for $item {
                type Definition = ItemDefinition;
                const DEFINITION: ItemDefinition = ItemDefinition {
                    image: Gear::$item.image(),
                    effect: ItemEffect(Effect::Gear(Gear::$item)),
                };
            }
        )+
    };
}

equipment! {
    IronSword("铁剑", IRON_SWORD, Weapon, Bonus { attack: 3, ..default() }),
    FrostSword("霜刃", FROST_SWORD, Weapon, Bonus { attack: 5, shield: 2, ..default() }),
    IronShield("铁盾", IRON_SHIELD, Shield, Bonus { defense: 3, shield: 2, ..default() }),
}
