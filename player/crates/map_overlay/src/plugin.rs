use crate::{overlay, walk};
use bevy::{
    camera::visibility::VisibilitySystems, prelude::*, transform::TransformSystems, ui::UiSystems,
};
use mota_map_index::CurrentMap;

/// 按当前查看的楼层和勇士状态更新战斗标注与行走伤害。
pub struct MapOverlayPlugin;

impl Plugin for MapOverlayPlugin {
    fn build(&self, app: &mut App) {
        // 在 Bevy 的 PostUpdate 为精灵添加材质前，完成旧角标的移除和新角标的创建。
        app.init_resource::<walk::Corners>().add_systems(
            Update,
            walk::sync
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
