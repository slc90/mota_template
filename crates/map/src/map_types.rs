//! 地图尺寸、方格坐标和图层标记。

use bevy::prelude::*;

/// 标记地板、墙壁等静态环境。图层标记不决定绘制顺序。
///
/// # 示例
///
/// 地板和钥匙占据同一格。隐藏静态层时，仍可以查看交互层中的钥匙。
///
/// ```
/// use bevy::prelude::*;
/// use mota_map::{GridPosition, InteractiveLayer, StaticLayer};
///
/// let mut world = World::new();
/// let cell = GridPosition { x: 1, y: 3 };
/// world.spawn((Name::new("地板"), cell.clone(), StaticLayer));
/// world.spawn((Name::new("黄钥匙"), cell, InteractiveLayer));
/// ```
#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct StaticLayer;

/// 标记怪物、道具、门等可交互对象。
///
/// # 示例
///
/// 一扇门可以同时出现在交互层和[事件层](EventLayer)，只需创建一个实体。
///
/// ```
/// use bevy::prelude::*;
/// use mota_map::{EventLayer, GridPosition, InteractiveLayer};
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

/// 标记事件触发位置。该标记只表示图层归属，不包含事件逻辑。
///
/// # 示例
///
/// 走廊中的剧情触发点没有可见形象，也可以单独标在事件层。
///
/// ```
/// use bevy::prelude::*;
/// use mota_map::{EventLayer, GridPosition};
///
/// let mut world = World::new();
/// world.spawn((GridPosition { x: 2, y: 4 }, EventLayer));
/// ```
#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct EventLayer;

/// 地图的宽高，以方格为单位。
///
/// # 示例
///
/// 一张 11 列、7 行的地图共有 77 个方格。尺寸组件挂在地图根实体上。
///
/// ```
/// use bevy::prelude::*;
/// use mota_map::MapSize;
///
/// let mut world = World::new();
/// world.spawn((Name::new("一楼"), MapSize { width: 11, height: 7 }));
/// ```
#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
pub struct MapSize {
    /// 每行的方格数。
    pub width: u32,
    /// 每列的方格数。
    pub height: u32,
}

/// 对象占用区域左下角的方格。地图左下角为 `(0, 0)`，向右和向上为正方向。
/// 添加坐标时会自动补上默认的 [`GridSize`]，也可以显式指定占用范围。
///
/// # 示例
///
/// 坐标从零开始，所以 11 列、7 行的地图右上角是 `(10, 6)`。
///
/// ```
/// use mota_map::{GridPosition, MapSize};
///
/// let size = MapSize { width: 11, height: 7 };
/// let top_right = GridPosition {
///     x: size.width - 1,
///     y: size.height - 1,
/// };
/// ```
#[derive(Component, Reflect, Default, Clone)]
#[reflect(Component)]
#[require(GridSize)]
pub struct GridPosition {
    /// 从左向右计数的列索引。
    pub x: u32,
    /// 从下向上计数的行索引。
    pub y: u32,
}

/// 对象从 [`GridPosition`] 开始向右、向上占据的矩形范围，默认为一格。
/// 图片伸出这个范围的部分不增加占用的方格。
#[derive(Component, Reflect, Clone, Copy, Debug, PartialEq, Eq)]
#[reflect(Component, Default)]
pub struct GridSize {
    /// 占据的列数。
    pub width: u32,
    /// 占据的行数。
    pub height: u32,
}

impl Default for GridSize {
    fn default() -> Self {
        Self {
            width: 1,
            height: 1,
        }
    }
}

impl GridSize {
    /// 判断位于 `origin` 的对象是否占据 `cell`，不考虑遮挡和通行规则。
    ///
    /// 例如，从 `(3, 3)` 开始占两列、两行的对象覆盖 `(4, 4)`，不覆盖 `(5, 4)`。
    pub fn contains(&self, origin: &GridPosition, cell: &GridPosition) -> bool {
        cell.x >= origin.x
            && cell.x - origin.x < self.width
            && cell.y >= origin.y
            && cell.y - origin.y < self.height
    }
}
