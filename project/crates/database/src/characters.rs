//! 角色对象。

use bevy::prelude::*;
use mota_map::InteractiveLayer;
use mota_map_render::RenderOrder;
use mota_project_images::characters::*;

/// 勇士。
pub fn hero() -> impl Scene {
    bsn! {
        Name({HERO.name}) InteractiveLayer RenderOrder::Normal(30)
        @{HERO}
    }
}
