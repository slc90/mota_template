use bevy::prelude::*;

/// 数据库对象用自身类型标识实例，关联定义决定初始属性。
pub trait DatabaseObject: Component {
    /// 同类对象共用的定义格式。
    type Definition: ObjectDefinition;
    /// 创建实例与查看条目共用的初始数据。
    const DEFINITION: Self::Definition;
}

/// 从一份定义创建地图对象的属性、外观和图层。
pub trait ObjectDefinition {
    /// 位置与机关角色由放置对象的地图提供。
    fn scene(self) -> impl Scene;
}

/// 地图对象当前的数据库类型，用于手册归类和判断同种怪物。
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DatabaseType(std::any::TypeId);

impl DatabaseType {
    /// 取得数据库对象的类型标识。
    pub fn of<T: DatabaseObject>() -> Self {
        Self(std::any::TypeId::of::<T>())
    }

    /// 更换对象类型，保留地图上的实例标记。
    pub fn replace<T: DatabaseObject + Default>(entity: &mut EntityWorldMut) {
        let old = entity.components::<&Self>().0;
        if let Some(marker) = entity.world().components().get_id(old) {
            entity.remove_by_id(marker);
        }
        entity.insert((Self::of::<T>(), T::default()));
    }
}
