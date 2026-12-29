//! 地图方格尺寸和图片对齐。

use crate::MapSprite;
use bevy::{prelude::*, sprite::Anchor};
use mota_grid::GridPosition;
use mota_grid::GridSize;

/// 在对齐和相机定位前同步渲染偏移。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct UpdateOffsets;

/// 渲染子实体相对对象方格的偏移，以格为单位。
#[derive(Component, Reflect, Default, PartialEq)]
#[reflect(Component)]
pub struct SpriteOffset(pub Vec2);

/// 整座塔共用的方格边长，默认每格 64 个世界单位。
#[derive(Resource)]
pub struct CellSize(pub f32);

impl Default for CellSize {
    fn default() -> Self {
        Self(64.0)
    }
}

impl CellSize {
    /// 占用区域底边中点的地图局部坐标。增加占用高度不会移动底边。
    ///
    /// 例如，每格边长为 64 时，位于 `(3, 3)` 的两格宽对象对齐到 `(256, 192)`。
    pub fn bottom_center(&self, position: &GridPosition, size: &GridSize) -> Vec2 {
        Vec2::new(
            position.x as f32 + size.width as f32 * 0.5,
            position.y as f32,
        ) * self.0
    }
}

pub(super) fn align_sprites(
    cell: Res<CellSize>,
    objects: Query<(Ref<GridPosition>, Ref<GridSize>)>,
    mut sprites: Query<
        (Ref<ChildOf>, Ref<SpriteOffset>, &mut Anchor, &mut Transform),
        With<MapSprite>,
    >,
) {
    for (parent, offset, mut anchor, mut transform) in &mut sprites {
        let Ok((position, size)) = objects.get(parent.parent()) else {
            continue;
        };
        let added = parent.is_changed() || transform.is_added();
        if added || anchor.is_added() {
            anchor.set_if_neq(Anchor::BOTTOM_CENTER);
        }
        if added
            || offset.is_changed()
            || cell.is_changed()
            || position.is_changed()
            || size.is_changed()
        {
            let xy = cell.bottom_center(&position, &size) + offset.0 * cell.0;
            transform.translation = xy.extend(transform.translation.z);
        }
    }
}
