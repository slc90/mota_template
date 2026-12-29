//! 地图对象的绘制顺序。

use crate::MapSprite;
use bevy::prelude::*;
use mota_appearance::RenderOrder;
use mota_grid::GridPosition;
use mota_grid::MapSize;
use std::cmp::Reverse;
// 按从后到前的顺序比较。普通对象先比较底行，再比较优先级。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum DrawKey {
    Background(u16),
    Normal(Reverse<u32>, u16),
}

fn sort_key(order: RenderOrder, y: u32) -> DrawKey {
    match order {
        RenderOrder::Background(priority) => DrawKey::Background(priority),
        RenderOrder::Normal(priority) => DrawKey::Normal(Reverse(y), priority),
    }
}

pub(super) fn sort_sprites(
    maps: Query<(Ref<MapSize>, Ref<Children>), With<Visibility>>,
    objects: Query<(&GridPosition, Option<&RenderOrder>, &Children)>,
    mut transforms: Query<&mut Transform, With<MapSprite>>,
    changed: Query<
        (),
        Or<(
            Changed<Children>,
            Changed<GridPosition>,
            Changed<RenderOrder>,
        )>,
    >,
    mut removed: RemovedComponents<RenderOrder>,
    mut sorted: Local<Vec<(Entity, DrawKey)>>,
) {
    let order_removed = !removed.is_empty();
    removed.clear();
    for (map, children) in &maps {
        if !order_removed
            && !map.is_added()
            && !children.is_changed()
            && !children.iter().any(|child| changed.contains(child))
        {
            continue;
        }
        sorted.clear();
        for child in children.iter() {
            let Ok((position, order, visuals)) = objects.get(child) else {
                continue;
            };
            let order = order.copied().unwrap_or_default();
            for sprite in visuals.iter().filter(|id| transforms.contains(*id)) {
                sorted.push((sprite, sort_key(order, position.y)));
            }
        }
        // 同键保留地图子实体顺序。将名次映射到 [0, 1)，避免直接把行号和优先级
        // 拼入浮点 Z 导致精度损失，也不随地图规模扩大相机所需的深度范围。
        sorted.sort_by_key(|&(_, key)| key);
        let count = sorted.len() as f32;
        for (index, &(entity, _)) in sorted.iter().enumerate() {
            if let Ok(mut transform) = transforms.get_mut(entity) {
                let z = index as f32 / count;
                if transform.translation.z != z {
                    transform.translation.z = z;
                }
            }
        }
    }
}
