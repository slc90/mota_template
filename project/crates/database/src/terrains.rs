//! 地形对象。

use bevy::prelude::*;
use mota_map::{InteractiveLayer, StaticLayer};
use mota_map_render::RenderOrder;
use mota_project_images::terrains::*;

/// 石板地面。
pub fn floor() -> impl Scene {
    bsn! {
        #Floor StaticLayer RenderOrder::Background(0)
        @{FLOOR}
    }
}

/// 石墙。
pub fn wall() -> impl Scene {
    bsn! {
        #Wall StaticLayer RenderOrder::Normal(0)
        @{WALL}
    }
}

/// 上楼梯。
pub fn stairs() -> impl Scene {
    bsn! {
        #Stairs StaticLayer RenderOrder::Normal(0)
        @{STAIRS}
    }
}

/// 黄门。
pub fn yellow_door() -> impl Scene {
    bsn! {
        #YellowDoor InteractiveLayer RenderOrder::Normal(10)
        @{YELLOW_DOOR}
    }
}
