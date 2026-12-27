use bevy::prelude::*;

/// 一个对象的详情，按展示顺序保存字段名称和值。
pub type Details = Vec<(&'static str, String)>;

/// 通过派生宏将标有 `#[viewer("名称")]` 的字段追加到对象详情中。
pub trait ViewerDetails: Component {
    /// 按字段声明顺序追加当前组件的游戏信息。
    fn append(&self, output: &mut Details);
}

#[doc(hidden)]
pub struct Registration {
    type_path: fn() -> &'static str,
    read: fn(EntityRef, &mut Details),
}

impl Registration {
    pub const fn of<T: ViewerDetails>() -> Self {
        Self {
            type_path: std::any::type_name::<T>,
            read: |entity, output| {
                if let Some(component) = entity.get::<T>() {
                    component.append(output);
                }
            },
        }
    }
}

inventory::collect!(Registration);

/// 在查看器启动时收集所有随数据库链接的详情读取函数。
#[derive(Resource)]
pub struct DetailRegistry(Vec<&'static Registration>);

impl Default for DetailRegistry {
    fn default() -> Self {
        let mut entries: Vec<_> = inventory::iter::<Registration>.into_iter().collect();
        entries.sort_by_key(|entry| (entry.type_path)());
        Self(entries)
    }
}

impl DetailRegistry {
    /// 从地图实例读取各组件的当前值，合并为同一份详情。
    pub fn read(&self, entity: EntityRef) -> Details {
        let mut output = Details::new();
        for entry in &self.0 {
            (entry.read)(entity, &mut output);
        }
        output
    }
}
