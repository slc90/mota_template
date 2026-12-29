use crate::{InstanceHandle, MapId, spawn_map};
use bevy::prelude::*;
use mota_grid::GridPosition;
use mota_grid::GridSize;
use mota_grid::MapSize;
use mota_group::GroupEntry;
use mota_map::MapDefinition;
use mota_map::MapGroup;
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

struct MapInfo {
    definition: &'static MapDefinition,
    path: String,
    size: MapSize,
}

/// 游戏与查看器共用的静态地图目录。对象被移除后仍可按句柄查阅其初始定义。
#[derive(Resource, Default)]
pub struct MapIndex {
    maps: Vec<MapInfo>,
    objects: HashMap<InstanceHandle, ObjectInfo>,
    types: HashMap<TypeId, Vec<InstanceHandle>>,
}

impl MapIndex {
    /// 逐张解析 BSN，记录对象类型和地图标记，供查看器查询。
    pub fn build(world: &mut World, maps: &MapGroup) -> Result<Self> {
        let mut index = Self::default();
        index.collect(world, maps, "", &mut |world, root| {
            world.despawn(root);
        })?;
        Ok(index)
    }

    /// 为一局游戏创建所有楼层，同时建立静态索引。返回的根实体按 MapId 排列。
    pub fn spawn_all(world: &mut World, maps: &MapGroup) -> Result<(Self, Vec<Entity>)> {
        let mut index = Self::default();
        let mut roots = Vec::new();
        if let Err(error) = index.collect(world, maps, "", &mut |_, root| roots.push(root)) {
            for root in roots {
                world.despawn(root);
            }
            return Err(error);
        }
        Ok((index, roots))
    }

    fn collect(
        &mut self,
        world: &mut World,
        group: &MapGroup,
        parent: &str,
        on_map: &mut impl FnMut(&mut World, Entity),
    ) -> Result {
        for entry in &group.entries {
            match entry {
                GroupEntry::Group(child) => {
                    self.collect(world, child, &format!("{parent}{} / ", child.name), on_map)?
                }
                GroupEntry::Item(def) => {
                    let map = MapId(self.maps.len());
                    let root = spawn_map(world, map, def)?;
                    self.maps.push(MapInfo {
                        definition: def,
                        path: format!("{parent}{}", def.name),
                        size: world.get::<MapSize>(root).ok_or("地图缺少尺寸")?.clone(),
                    });
                    let result = self.record(world, root);
                    on_map(world, root);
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
        self.maps.get(id.0).map(|entry| entry.path.as_str())
    }

    /// 按工程目录顺序列出编号和完整路径。
    pub fn paths(&self) -> impl Iterator<Item = (MapId, &str)> {
        self.maps
            .iter()
            .enumerate()
            .map(|(id, map)| (MapId(id), map.path.as_str()))
    }

    /// 按静态定义的身份查找地图，同名地图和目录调整都不影响引用。
    pub fn id(&self, definition: &'static MapDefinition) -> Option<MapId> {
        self.maps
            .iter()
            .position(|entry| std::ptr::eq(entry.definition, definition))
            .map(MapId)
    }

    /// 取得对应楼层的定义和布局尺寸，无需先创建场景。
    pub fn map(&self, id: MapId) -> Option<(&'static MapDefinition, &MapSize)> {
        self.maps.get(id.0).map(|map| (map.definition, &map.size))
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
