use crate::{EventLayer, GridPosition};
use bevy::prelude::*;
use mota_database::{DatabaseObject, ObjectDefinition};
use std::any::TypeId;

/// 地图对象对应的数据库类型。按类型归类时不依赖名称、外观或额外的机关标记。
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DatabaseType(TypeId);

/// 放置时可附加的机关角色、楼梯出入口和查看图层标记。
pub trait PlacementMarker: Component + Default {}
impl PlacementMarker for EventLayer {}

/// 用类型的关联定义创建对象，额外挂上类型本身和方格坐标。
pub fn object<T: DatabaseObject + Default>(x: u32, y: u32) -> impl Scene {
    bsn! {
        template(|_| Ok(T::default()))
        template(|_| Ok(DatabaseType(TypeId::of::<T>())))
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
