use crate::overlay;
use bevy::{prelude::*, transform::TransformSystems, ui::UiSystems};
use mota_map_index::CurrentMap;

/// 按当前楼层的怪物实例显示地图伤害和攻击临界。
pub struct MapOverlayPlugin;

impl Plugin for MapOverlayPlugin {
    fn build(&self, app: &mut App) {
        // 进入楼层的第一帧就要填入数值，并赶在默认字体应用和变换传播前完成。
        app.add_systems(
            PostUpdate,
            (overlay::spawn, overlay::sync)
                .chain()
                .run_if(resource_exists::<CurrentMap>)
                .before(TransformSystems::Propagate)
                .before(UiSystems::Prepare),
        );
    }
}
