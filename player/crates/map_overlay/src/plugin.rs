use crate::overlay;
use bevy::{
    camera::visibility::VisibilitySystems, prelude::*, transform::TransformSystems, ui::UiSystems,
};
use mota_map_index::CurrentMap;

/// 按当前楼层的怪物实例显示阶段血条、地图伤害和攻击临界。
pub struct MapOverlayPlugin;

impl Plugin for MapOverlayPlugin {
    fn build(&self, app: &mut App) {
        // 回放首帧可能已切换阶段。先替换精灵，避免 PostUpdate 给已移除的精灵添加网格。
        app.add_systems(
            Update,
            overlay::refresh_forms
                .after(player_lifecycle::MapActivity)
                .run_if(resource_exists::<CurrentMap>),
        );
        // 进入楼层的第一帧就要填入数值，并赶在默认字体应用和变换传播前完成。
        app.add_systems(
            PostUpdate,
            (overlay::spawn, overlay::sync)
                .chain()
                .run_if(resource_exists::<CurrentMap>)
                .before(TransformSystems::Propagate)
                .before(VisibilitySystems::VisibilityPropagate)
                .before(UiSystems::Prepare),
        );
        // 标题界面预览存档时还没有当前楼层。
        app.add_systems(
            PostUpdate,
            overlay::sync_visibility
                .after(overlay::spawn)
                .before(VisibilitySystems::VisibilityPropagate),
        );
    }
}
