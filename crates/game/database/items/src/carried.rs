use crate::{Effect, ItemDefinition, ItemEffect};
use bevy::prelude::*;
use mota_image::{ImageInfo, items::*};
use mota_object::DatabaseObject;

// 同一条定义同时提供地图对象和背包条目，声明顺序即物品栏顺序。
macro_rules! carried_items {
    ($(#[$doc:meta])* $category:ident; $($kind:ident, $image:ident, $name:literal, $description:literal;)+) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Reflect, serde::Serialize, serde::Deserialize)]
        pub enum $category {
            $(#[doc = $name] $kind,)+
        }

        impl $category {
            /// 按声明顺序提供同类道具的数据库条目。
            pub fn definitions() -> impl Iterator<Item = ItemDefinition> {
                [$($kind::DEFINITION,)+].into_iter()
            }

            /// 地图和物品栏共用的名称与图标。
            pub const fn image(self) -> ImageInfo {
                match self { $(Self::$kind => $image,)+ }
            }

            /// 物品详情和数据库共用的使用说明。
            pub fn description(self) -> &'static str {
                match self { $(Self::$kind => $description,)+ }
            }
        }

        $(
            #[doc = $name]
            #[derive(Component, Default, Clone, Copy)]
            #[require(mota_appearance::SpriteSize = mota_appearance::SpriteSize(Vec2::splat(64.)))]
            pub struct $kind;

            impl DatabaseObject for $kind {
                type Definition = ItemDefinition;
                const DEFINITION: ItemDefinition = ItemDefinition {
                    image: $image,
                    effect: ItemEffect(Effect::$category($category::$kind)),
                };
            }
        )+
    };
}

carried_items! {
    /// 从物品栏主动使用的消耗道具。
    Tool;
    Pickaxe, PICKAXE, "破墙镐", "破坏面前一格的普通墙或暗墙。";
    IcePick, ICE_PICK, "破冰镐", "破坏面前一格的冰墙或暗冰。";
    FrostBadge, FROST_BADGE, "冰冻徽章", "清除面前一格的熔岩或暗熔。";
    Earthquake, EARTHQUAKE, "地震卷轴", "破坏整层的普通墙和暗墙。没有墙也会消耗。";
    DoorWand, DOOR_WAND, "随意门", "将面前的专用墙、网、蓝门、红门、绿门或铁门变成黄门。";
    MasterKey, MASTER_KEY, "大黄门钥匙", "打开整层的黄门。没有黄门也会消耗。";
    Bomb, BOMB, "炸弹", "直接消灭面前的非首领怪物，不获得奖励。";
    HolyHammer, HOLY_HAMMER, "圣锤", "消灭上下左右相邻的非首领怪物，不获得奖励。";
    DivineSword, DIVINE_SWORD, "神者之剑", "把面前的非首领怪物变成普通绿头怪。";
    SymmetryFlyer, SYMMETRY_FLYER, "中心对称飞行器", "飞到本层中心对称的位置。落点必须是可通行的空地。";
    Ascender, ASCENDER, "上楼器", "前往同一座塔的上一层，可以到达未去过的楼层。";
    Descender, DESCENDER, "下楼器", "前往同一座塔的下一层，可以到达未去过的楼层。";
}

carried_items! {
    /// 放入背包后持续生效的宝物。
    Treasure;
    HolyCross, HOLY_CROSS, "圣十字架", "持有时无视怪物的无敌属性。";
    Detector, DETECTOR, "探知器", "持有时能看见探测范围内的潜伏怪物。";
    LuckyCoin, LUCKY_COIN, "幸运金币", "战斗胜利时获得双倍金币，经验不变。";
    DragonDagger, DRAGON_DAGGER, "屠龙匕首", "对魔龙每击造成的伤害翻倍，无法破防时仍为零。";
}
