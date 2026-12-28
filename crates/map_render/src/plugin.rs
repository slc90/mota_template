//! 地图渲染插件装配。

use crate::{
    alignment::{CellSize, align_sprites},
    animation::{AnimateMap, advance, order_layers},
    order::sort_sprites,
};
use bevy::{prelude::*, transform::TransformSystems};
use mota_map::MapSize;

/// 为地图根实体补齐变换和可见性，在变换传播前更新对象的对齐和遮挡。
///
/// 在 Bevy 的 `DefaultPlugins` 之后添加。图片默认按原始帧尺寸显示，
/// 插件保留 [`Sprite::custom_size`] 和 [`Transform::scale`] 的设置。
pub struct MapRenderPlugin;

impl Plugin for MapRenderPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CellSize>()
            .register_required_components::<MapSize, Transform>()
            .register_required_components::<MapSize, Visibility>()
            .add_systems(Update, advance.in_set(AnimateMap))
            .add_systems(
                PostUpdate,
                (align_sprites, sort_sprites, order_layers)
                    .chain()
                    .before(TransformSystems::Propagate),
            );
    }
}
