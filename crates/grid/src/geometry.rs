use bevy::prelude::*;
/// 地图的宽高，以方格为单位。
///
/// # 示例
///
/// 一张 11 列、7 行的地图共有 77 个方格。尺寸组件挂在地图根实体上。
///
/// ```
/// use bevy::prelude::*;
/// use mota_grid::MapSize;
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
/// use mota_grid::GridPosition;
/// use mota_grid::MapSize;
///
/// let size = MapSize { width: 11, height: 7 };
/// let top_right = GridPosition {
///     x: size.width - 1,
///     y: size.height - 1,
/// };
/// ```
#[derive(serde::Serialize, serde::Deserialize, Component, Reflect, Default, Clone)]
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
