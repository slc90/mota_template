//! 对象查看图层与放置标记。

use bevy::prelude::*;

/// 标记地板、墙壁等静态环境。图层标记不决定绘制顺序。
///
/// # 示例
///
/// 地板和钥匙占据同一格。查看交互层时，地板淡化，钥匙保持原色。
///
/// ```
/// use bevy::prelude::*;
/// use mota_grid::GridPosition;
/// use mota_object::InteractiveLayer;
/// use mota_object::StaticLayer;
///
/// let mut world = World::new();
/// let cell = GridPosition { x: 1, y: 3 };
/// world.spawn((Name::new("地板"), cell.clone(), StaticLayer));
/// world.spawn((Name::new("黄钥匙"), cell, InteractiveLayer));
/// ```
#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct StaticLayer;

/// 标记承担战斗、拾取、开门、上下楼等常规交互的对象。
///
/// # 示例
///
/// 普通黄门只需交互层标记。如果开门还会触发剧情，给同一个实体加上事件层标记。
///
/// ```
/// use bevy::prelude::*;
/// use mota_object::EventLayer;
/// use mota_grid::GridPosition;
/// use mota_object::InteractiveLayer;
///
/// let mut world = World::new();
/// world.spawn((
///     Name::new("黄门"),
///     GridPosition { x: 5, y: 5 },
///     InteractiveLayer,
///     EventLayer,
/// ));
/// ```
#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct InteractiveLayer;

/// 标记剧情、机关联动等特殊事件的触发位置。标记只表示查看图层归属，不包含事件逻辑。
/// 常规交互由 `InteractiveLayer` 标记。对象还会触发特殊事件时，可以同时携带两种标记。
///
/// # 示例
///
/// 走廊中的剧情触发点没有可见形象，也可以单独标在事件层。
///
/// ```
/// use bevy::prelude::*;
/// use mota_object::EventLayer;
/// use mota_grid::GridPosition;
///
/// let mut world = World::new();
/// world.spawn((GridPosition { x: 2, y: 4 }, EventLayer));
/// ```
#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct EventLayer;

/// 放置时可附加的机关角色、楼梯出入口和查看图层标记。
pub trait PlacementMarker: Component + Default {}
impl PlacementMarker for EventLayer {}
