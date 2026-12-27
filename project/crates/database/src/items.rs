//! 道具对象。

use bevy::prelude::*;
use mota_details::ViewerDetails;
use mota_map::InteractiveLayer;
use mota_map_render::RenderOrder;
use mota_project_images::items::*;
use std::fmt;

/// 道具提供的效果。
#[derive(Component, ViewerDetails)]
pub struct ItemEffect(#[viewer("作用")] pub Effect);

/// 这座塔中的道具效果及其数值。
pub enum Effect {
    /// 开启一扇黄门。
    UnlockYellowDoor,
    /// 增加生命值。
    Health(u32),
    /// 增加防御力。
    Defense(u32),
}

impl fmt::Display for Effect {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnlockYellowDoor => f.write_str("开启一扇黄门"),
            Self::Health(value) => write!(f, "生命 +{value}"),
            Self::Defense(value) => write!(f, "防御 +{value}"),
        }
    }
}

/// 黄钥匙。
pub fn yellow_key() -> impl Scene {
    bsn! {
        Name({YELLOW_KEY.name}) InteractiveLayer RenderOrder::Normal(10)
        template(|_| Ok(ItemEffect(Effect::UnlockYellowDoor)))
        @{YELLOW_KEY}
    }
}

/// 红药水。
pub fn red_potion() -> impl Scene {
    bsn! {
        Name({RED_POTION.name}) InteractiveLayer RenderOrder::Normal(10)
        template(|_| Ok(ItemEffect(Effect::Health(100))))
        @{RED_POTION}
    }
}

/// 蓝宝石。
pub fn blue_gem() -> impl Scene {
    bsn! {
        Name({BLUE_GEM.name}) InteractiveLayer RenderOrder::Normal(10)
        template(|_| Ok(ItemEffect(Effect::Defense(1))))
        @{BLUE_GEM}
    }
}
