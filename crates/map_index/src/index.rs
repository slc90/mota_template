use crate::{InstanceHandle, MapId, spawn_map};
use bevy::prelude::*;
use mota_group::GroupEntry;
use mota_map::{GridPosition, GridSize, MapGroup};
use std::{any::TypeId, collections::HashMap};

/// 同一对象占用多格时只有一份记录。
pub struct ObjectInfo {
    /// 对象在地图中的名称。
    pub name: String,
    /// 占用区域左下角。
    pub position: GridPosition,
    /// 占用区域大小。
    pub size: GridSize,
}

/// 供游戏和查看器共用的静态地图目录，无需保留各层场景实体。
#[derive(Resource, Default)]
pub struct MapIndex {
    paths: Vec<String>,
    objects: HashMap<InstanceHandle, ObjectInfo>,
    types: HashMap<TypeId, Vec<InstanceHandle>>,
}

impl MapIndex {
    /// 图片加载后逐张解析 BSN，记录对象类型和地图标记，每张读取完立即释放。
    pub fn build(world: &mut World, maps: &MapGroup) -> Result<Self> {
        let mut index = Self::default();
        index.collect(world, maps, "")?;
        Ok(index)
    }

    fn collect(&mut self, world: &mut World, group: &MapGroup, parent: &str) -> Result {
        for entry in &group.entries {
            match entry {
                GroupEntry::Group(child) => {
                    self.collect(world, child, &format!("{parent}{} / ", child.name))?
                }
                GroupEntry::Item(def) => {
                    let map = MapId(self.paths.len());
                    self.paths.push(format!("{parent}{}", def.name));
                    let root = spawn_map(world, map, *def)?;
                    let result = self.record(world, root);
                    world.despawn(root);
                    result?;
                }
            }
        }
        Ok(())
    }

    fn record(&mut self, world: &World, root: Entity) -> Result {
        let Some(children) = world.get::<Children>(root) else {
            return Ok(());
        };
        for entity in children.iter() {
            let item = world.entity(entity);
            let handle = *item.get::<InstanceHandle>().ok_or("地图对象缺少句柄")?;
            let Some(position) = item.get::<GridPosition>() else {
                continue;
            };
            let size = item.get::<GridSize>().copied().unwrap_or_default();
            self.objects.insert(
                handle,
                ObjectInfo {
                    name: item
                        .get::<Name>()
                        .map_or("未命名对象", Name::as_str)
                        .to_owned(),
                    position: position.clone(),
                    size,
                },
            );
            for id in item.archetype().iter_components() {
                if let Some(ty) = world.components().get_info(id).and_then(|c| c.type_id()) {
                    self.types.entry(ty).or_default().push(handle);
                }
            }
        }
        Ok(())
    }

    /// 包含分组名称的地图路径。
    pub fn path(&self, id: MapId) -> Option<&str> {
        self.paths.get(id.0).map(String::as_str)
    }

    /// 按实例句柄读取静态信息。
    pub fn get(&self, id: InstanceHandle) -> Option<&ObjectInfo> {
        self.objects.get(&id)
    }

    /// 按地图顺序和放置顺序列出具有指定组件的全部实例。
    pub fn matching(&self, ty: TypeId) -> &[InstanceHandle] {
        self.types.get(&ty).map_or(&[], Vec::as_slice)
    }

    /// 获取特定角色的全部实例。
    pub fn with<T: Component>(&self) -> &[InstanceHandle] {
        self.matching(TypeId::of::<T>())
    }
}
