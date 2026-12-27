//! 地形对象。

use bevy::prelude::*;
use mota_map::{InteractiveLayer, StaticLayer};
use mota_map_render::RenderOrder;
use mota_project_images::terrains::*;

/// 石板地面。
pub fn floor() -> impl Scene {
    bsn! {
        Name({FLOOR.name}) StaticLayer RenderOrder::Background(0)
        @{FLOOR}
    }
}

/// 石墙。
pub fn wall() -> impl Scene {
    bsn! {
        Name({WALL.name}) StaticLayer RenderOrder::Normal(0)
        @{WALL}
    }
}

/// 上楼梯。
pub fn stairs() -> impl Scene {
    bsn! {
        Name({STAIRS.name}) InteractiveLayer RenderOrder::Normal(0)
        @{STAIRS}
    }
}

/// 使用黄钥匙开启的门，机关标记由地图另外指定。
#[derive(Component, Clone, Default)]
pub struct YellowDoor;

/// 黄门。
pub fn yellow_door() -> impl Scene {
    bsn! {
        Name({YELLOW_DOOR.name}) YellowDoor InteractiveLayer RenderOrder::Normal(10)
        @{YELLOW_DOOR}
    }
}
