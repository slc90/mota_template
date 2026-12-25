//! 怪物对象。

use bevy::prelude::*;
use mota_map::{GridSize, InteractiveLayer};
use mota_map_render::RenderOrder;
use mota_project_images::monsters::*;

/// 绿头怪。
pub fn green_slime() -> impl Scene {
    bsn! {
        #GreenSlime InteractiveLayer RenderOrder::Normal(20)
        @{GREEN_SLIME}
    }
}

/// 小蝙蝠。
pub fn bat() -> impl Scene {
    bsn! {
        #Bat InteractiveLayer RenderOrder::Normal(20)
        @{BAT}
    }
}

/// 红龙，占据 3 × 3 格。
pub fn dragon() -> impl Scene {
    bsn! {
        #Dragon InteractiveLayer RenderOrder::Normal(20)
        GridSize { width: 3, height: 3 }
        @{DRAGON}
    }
}
