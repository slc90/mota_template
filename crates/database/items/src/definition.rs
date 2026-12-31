//! 道具对象。

use bevy::prelude::*;
use mota_animation::Source;
use mota_appearance::{Appearance, RenderOrder};
use mota_details::ViewerDetails;
use mota_image::ImageInfo;
use mota_image::items::*;
use mota_object::InteractiveLayer;
use mota_object::{DatabaseObject, ObjectDefinition};
use std::fmt;

/// 道具提供的效果。
#[derive(Component, Clone, Copy, ViewerDetails)]
#[require(mota_object::Passage = mota_object::Passage::OnEnter)]
pub struct ItemEffect(#[viewer("作用")] pub Effect);

/// 这座塔中的道具效果及其数值。
#[derive(Clone, Copy)]
pub enum Effect {
    /// 放入背包，供玩家主动使用。
    Tool(crate::Tool),
    /// 放入背包，穿戴后获得属性加成。
    Gear(crate::Gear),
    /// 放入背包，使用时解除对应异常状态。
    Remedy(crate::Remedy),
    /// 开启一扇黄门。
    UnlockYellowDoor,
    /// 增加生命值。
    Health(u32),
    /// 增加防御力。
    Defense(u32),
    /// 获得楼层传送器。
    Teleporter,
    /// 圣十字架。
    HolyCross,
    /// 探知器。
    Detector,
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tool(tool) => f.write_str(tool.description()),
            Self::Gear(item) => write!(f, "{}，穿戴后{}", item.slot().name(), item.bonus()),
            Self::Remedy(kind) => f.write_str(kind.description()),
            Self::UnlockYellowDoor => f.write_str("开启一扇黄门"),
            Self::Health(value) => write!(f, "生命 +{value}"),
            Self::Detector => f.write_str("探测附近潜伏的怪物"),
            Self::HolyCross => f.write_str("解除怪物的无敌属性"),
            Self::Teleporter => f.write_str("在去过的楼层之间传送"),
            Self::Defense(value) => write!(f, "防御 +{value}"),
        }
    }
}

/// 用于创建道具场景和查看道具作用的定义。
pub struct ItemDefinition {
    /// 原始图片。
    pub image: ImageInfo,
    /// 拾取效果。
    pub effect: ItemEffect,
}

impl ObjectDefinition for ItemDefinition {
    fn scene(self) -> impl Scene {
        let Self { image, effect } = self;
        bsn! {
            Name({image.name}) InteractiveLayer RenderOrder::Normal(10)
            template(move |_| Ok(effect))
            template(move |_| Ok(Appearance(Source::Image(image))))
        }
    }
}

/// 黄钥匙。
#[derive(Component, Default, Clone, Copy)]
pub struct YellowKey;

impl DatabaseObject for YellowKey {
    type Definition = ItemDefinition;
    const DEFINITION: ItemDefinition = ItemDefinition {
        image: YELLOW_KEY,
        effect: ItemEffect(Effect::UnlockYellowDoor),
    };
}

/// 红药水。
#[derive(Component, Default, Clone, Copy)]
pub struct RedPotion;

impl DatabaseObject for RedPotion {
    type Definition = ItemDefinition;
    const DEFINITION: ItemDefinition = ItemDefinition {
        image: RED_POTION,
        effect: ItemEffect(Effect::Health(100)),
    };
}

/// 蓝宝石。
#[derive(Component, Default, Clone, Copy)]
pub struct BlueGem;

impl DatabaseObject for BlueGem {
    type Definition = ItemDefinition;
    const DEFINITION: ItemDefinition = ItemDefinition {
        image: BLUE_GEM,
        effect: ItemEffect(Effect::Defense(1)),
    };
}

/// 可在物品菜单中反复使用的楼层传送器。
#[derive(Component, Default, Clone, Copy)]
#[require(mota_appearance::SpriteSize = mota_appearance::SpriteSize(Vec2::splat(64.)))]
pub struct Teleporter;

impl DatabaseObject for Teleporter {
    type Definition = ItemDefinition;
    const DEFINITION: ItemDefinition = ItemDefinition {
        image: TELEPORTER,
        effect: ItemEffect(Effect::Teleporter),
    };
}

/// 探知器。
#[derive(Component, Default, Clone, Copy)]
#[require(mota_appearance::SpriteSize = mota_appearance::SpriteSize(Vec2::splat(64.)))]
pub struct Detector;

impl DatabaseObject for Detector {
    type Definition = ItemDefinition;
    const DEFINITION: ItemDefinition = ItemDefinition {
        image: DETECTOR,
        effect: ItemEffect(Effect::Detector),
    };
}

/// 圣十字架。
#[derive(Component, Default, Clone, Copy)]
#[require(mota_appearance::SpriteSize = mota_appearance::SpriteSize(Vec2::splat(64.)))]
pub struct HolyCross;

impl DatabaseObject for HolyCross {
    type Definition = ItemDefinition;
    const DEFINITION: ItemDefinition = ItemDefinition {
        image: HOLY_CROSS,
        effect: ItemEffect(Effect::HolyCross),
    };
}
