use bevy::prelude::*;
use mota_grid::GridPosition;
pub use mota_object::DatabaseType;
use mota_object::PlacementMarker;
use mota_object::{DatabaseObject, ObjectDefinition};

/// 用类型的关联定义创建对象，额外挂上类型本身和方格坐标。
pub fn object<T: DatabaseObject + Default>(x: u32, y: u32) -> impl Scene {
    bsn! {
        template(|_| Ok(T::default()))
        template(|_| Ok(DatabaseType::of::<T>()))
        @{T::DEFINITION.scene()}
        GridPosition {x: x, y: y}
    }
}

/// 只允许地图给对象追加声明过的实例标记。
pub fn marker<M: PlacementMarker + Default>() -> impl Scene {
    bsn! { template(|_| Ok(M::default())) }
}

/// 按地图指定的枚举值放置实例标记。
pub fn marker_value<M: PlacementMarker + Copy>(value: M) -> impl Scene {
    bsn! { template(move |_| Ok(value)) }
}

/// 单只怪物指定的掉落道具，和直接摆放的道具使用同一份场景定义。
#[derive(Component, Clone, Copy)]
pub struct MonsterDrop(fn(u32, u32) -> Box<dyn Scene>);

impl PlacementMarker for MonsterDrop {}

/// 用道具类型指定掉落，例如 `Bat at (7, 6) { drops(YellowKey) };`。
pub fn drops<T: DatabaseObject<Definition = mota_items::ItemDefinition> + Default>(
    _: T,
) -> MonsterDrop {
    MonsterDrop(|x, y| Box::new(object::<T>(x, y)))
}

impl MonsterDrop {
    /// 在指定格创建掉落道具的场景。
    pub fn scene(self, position: GridPosition) -> Box<dyn Scene> {
        (self.0)(position.x, position.y)
    }
}
