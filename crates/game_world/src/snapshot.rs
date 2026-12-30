use bevy::prelude::*;
use mota_ailments::{Poison, Weakness};
use mota_attributes::*;
use mota_characters::{Facing, Hero};
use mota_control::{HeroControl, MenuAccess};
use mota_dialogue::DialogueQueue;
use mota_event::EventSnapshot;
use mota_grid::GridPosition;
use mota_inventory::Inventory;
use mota_map::DatabaseType;
use mota_map_index::{CurrentMap, InstanceHandle, MapId, MapIndex};
use mota_shop_rules::ShopPurchases;
use mota_travel::{PendingTravel, Visited};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 一局游戏在暂停时的完整进度。地图定义和规则由当前工程提供。
#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    maps: Vec<Floor>,
    components: Components,
    purchases: ShopPurchases,
    access: MenuAccess,
    events: EventSnapshot,
}

#[derive(Serialize, Deserialize)]
struct Floor {
    visited: bool,
    // 保留实际交互顺序。勇士换层后仍用出生地图上的实例句柄。
    objects: Vec<InstanceHandle>,
}

// 用同一份组件声明生成双向转换。每种组件只存持有它的对象。
macro_rules! components {
    ($($field:ident: $ty:ty),+ $(,)?) => {
        #[derive(Default, Serialize, Deserialize)]
        struct Components {
            $($field: Vec<(InstanceHandle, $ty)>,)+
        }
        impl Components {
            fn collect(&mut self, id: InstanceHandle, object: EntityRef) {
                $(if let Some(value) = object.get::<$ty>() {
                    self.$field.push((id, value.clone()));
                })+
            }

            fn apply(&self, world: &mut World, objects: &HashMap<InstanceHandle, Entity>) -> Result {
                // 清掉布局提供的初值，使存档中已解除的状态也能正确恢复。
                for &entity in objects.values() {
                    world.entity_mut(entity).remove::<($($ty,)+)>();
                }
                $(for (id, value) in &self.$field {
                    let entity = *objects.get(id).ok_or("存档组件找不到所属对象")?;
                    world.entity_mut(entity).insert(value.clone());
                })+
                Ok(())
            }
        }
    };
}

components! {
    positions: GridPosition,
    facing: Facing,
    level: Level,
    health: Health,
    attack: Attack,
    defense: Defense,
    shield: Shield,
    experience: Experience,
    gold: Gold,
    inventory: Inventory,
    poison: Poison,
    weakness: Weakness,
}

impl Snapshot {
    /// 在手动存档或本步交互尚未入队时采集，不推进游戏事件。
    pub fn capture(world: &mut World) -> Result<Self> {
        world.flush();
        let events = EventSnapshot::capture(world)?;
        let mut roots: Vec<_> = world
            .query::<(&MapId, Entity)>()
            .iter(world)
            .map(|(id, root)| (id.0, root))
            .collect();
        roots.sort_unstable_by_key(|&(id, _)| id);
        let mut components = Components::default();
        let mut maps = Vec::new();
        for (_, root) in roots {
            let mut objects = Vec::new();
            for child in world
                .get::<Children>(root)
                .into_iter()
                .flat_map(|list| list.iter())
            {
                let object = world.entity(child);
                if let Some(&id) = object.get::<InstanceHandle>() {
                    objects.push(id);
                    components.collect(id, object);
                } else if object.contains::<DatabaseType>() {
                    return Err("地图对象缺少实例句柄".into());
                }
            }
            maps.push(Floor {
                visited: world.get::<Visited>(root).is_some(),
                objects,
            });
        }
        Ok(Self {
            maps,
            components,
            events,
            purchases: world.resource::<ShopPurchases>().clone(),
            access: *world.resource::<MenuAccess>(),
        })
    }

    /// 落脚交互在移动完成后才发起，撤回时应回到迈出这一步前的方格。
    pub(super) fn before_step(
        world: &mut World,
        hero: InstanceHandle,
        origin: GridPosition,
    ) -> Result<Self> {
        let mut snapshot = Self::capture(world)?;
        let (_, position) = snapshot
            .components
            .positions
            .iter_mut()
            .find(|(id, _)| *id == hero)
            .ok_or("撤回记录缺少勇士位置")?;
        *position = origin;
        Ok(snapshot)
    }

    /// 用快照重建本局。发生恢复错误时，调用方结束游戏。
    pub fn restore(self, world: &mut World) -> Result {
        crate::clear(world);
        let roots = self.populate(world)?;
        world.insert_resource(self.purchases);
        world.insert_resource(self.access);
        world.insert_resource(DialogueQueue::default());
        world.insert_resource(PendingTravel::default());
        self.events.restore(world, &roots)
    }

    /// 在独立世界中还原地图和对象，供只读查询。这里不安装或执行事件。
    pub fn inspect(&self, assets: &AssetServer) -> Result<World> {
        let mut world = World::new();
        // 地图使用 Rust 内联场景。Bevy 展开场景时需要资源服务器和场景补丁集合。
        world.insert_resource(assets.clone());
        world.init_resource::<Assets<bevy::scene::ScenePatch>>();
        self.populate(&mut world)?;
        Ok(world)
    }

    fn populate(&self, world: &mut World) -> Result<Vec<Entity>> {
        let (index, roots) = MapIndex::spawn_all(world, &mota_maps::maps())?;
        let mut initial: HashMap<_, _> = world
            .query::<(&InstanceHandle, Entity)>()
            .iter(world)
            .map(|(id, entity)| (*id, entity))
            .collect();
        let mut present = HashMap::new();
        for (i, floor) in self.maps.iter().enumerate() {
            let root = *roots.get(i).ok_or("存档中的楼层不存在")?;
            let mut children = Vec::new();
            for id in &floor.objects {
                let entity = initial.remove(id).ok_or("存档中的地图对象不存在")?;
                present.insert(*id, entity);
                children.push(entity);
            }
            world.entity_mut(root).replace_children(&children);
            if floor.visited {
                world.entity_mut(root).insert(Visited);
            }
        }
        // 被移除的对象仍保留在静态索引中，后续事件可以查询来源。
        for entity in initial.into_values() {
            world.despawn(entity);
        }
        self.components.apply(world, &present)?;
        let (hero, parent) = world
            .query_filtered::<(Entity, &ChildOf), With<Hero>>()
            .single(world)
            .map_err(|_| "无法确定存档中勇士所在的楼层")?;
        world.insert_resource(CurrentMap(parent.parent()));
        world.entity_mut(hero).insert(HeroControl::Free);
        world.insert_resource(index);
        Ok(roots)
    }
}
