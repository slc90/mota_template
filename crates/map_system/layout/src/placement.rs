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
pub fn marker<M: PlacementMarker>() -> impl Scene {
    bsn! { template(|_| Ok(M::default())) }
}

/// 按地图指定的枚举值放置实例标记。
pub fn marker_value<M: PlacementMarker + Copy>(value: M) -> impl Scene {
    bsn! { template(move |_| Ok(value)) }
}
