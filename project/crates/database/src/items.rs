//! 道具对象。

use bevy::prelude::*;
use mota_map::InteractiveLayer;
use mota_map_render::RenderOrder;
use mota_project_images::items::*;

/// 黄钥匙。
pub fn yellow_key() -> impl Scene {
    bsn! {
        #YellowKey InteractiveLayer RenderOrder::Normal(10)
        @{YELLOW_KEY}
    }
}

/// 红药水。
pub fn red_potion() -> impl Scene {
    bsn! {
        #RedPotion InteractiveLayer RenderOrder::Normal(10)
        @{RED_POTION}
    }
}

/// 蓝宝石。
pub fn blue_gem() -> impl Scene {
    bsn! {
        #BlueGem InteractiveLayer RenderOrder::Normal(10)
        @{BLUE_GEM}
    }
}
