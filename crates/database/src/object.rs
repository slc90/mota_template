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
