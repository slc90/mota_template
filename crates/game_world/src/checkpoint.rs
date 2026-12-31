use crate::snapshot::{self, ChangedStored, Components, Floor, Globals, Stored};
use crate::undo::{AutoUndoDefeat, Pending};
use bevy::prelude::*;
use mota_characters::{CharacterDefinition, Hero};
use mota_control::HeroControl;
use mota_grid::GridPosition;
use mota_map_index::{CurrentMap, InstanceHandle, MapId, MapIndex, spawn_map};
use mota_travel::Visited;
use std::{collections::HashMap, sync::Arc};

// 楼层根实体和勇士在一局内始终存在。读档时随旧局清空这些引用。
pub(super) struct Checkpoint {
    hero: Entity,
    characters: HashMap<InstanceHandle, Entity>,
    attributes: Components,
    floors: Vec<(Entity, Arc<Layer>)>,
    globals: Globals,
}

struct Layer {
    floor: Floor,
    components: Components,
}

// 当前楼层和历史记录共享只读数据。失效后在下次采集时才重新读取。
#[derive(Component)]
pub(super) struct Cached(Option<Arc<Layer>>);

// 组件移除后 Changed 已经查不到它。移除对象时也在这里使原楼层失效。
pub(super) fn removed(
    event: On<Remove<Stored>>,
    objects: Query<&ChildOf, (With<InstanceHandle>, Without<CharacterDefinition>)>,
    mut caches: Query<&mut Cached>,
) {
    if let Ok(parent) = objects.get(event.entity)
        && let Ok(mut cached) = caches.get_mut(parent.parent())
    {
        cached.0 = None;
    }
}

// 仅在采集和恢复时运行。缓存系统的上次运行时刻就是变化检测的起点。
fn invalidate(
    changed: Query<
        &ChildOf,
        (
            With<InstanceHandle>,
            Without<CharacterDefinition>,
            ChangedStored,
        ),
    >,
    reordered: Query<Entity, (With<MapId>, Changed<Children>)>,
    mut caches: Query<&mut Cached>,
) {
    for root in reordered.iter().chain(changed.iter().map(ChildOf::parent)) {
        if let Ok(mut cached) = caches.get_mut(root) {
            cached.0 = None;
        }
    }
}

fn current(world: &World, root: Entity) -> Option<&Arc<Layer>> {
    world
        .get::<Cached>(root)?
        .0
        .as_ref()
        .filter(|layer| layer.floor.visited == world.get::<Visited>(root).is_some())
}

impl Checkpoint {
    /// 勇士停在当前格时，直接以此处为恢复位置。
    pub(super) fn current(world: &mut World, hero: Entity) -> Result<Self> {
        let (&id, pos) = world
            .entity(hero)
            .components::<(&InstanceHandle, &GridPosition)>();
        Self::capture(world, hero, id, pos.clone())
    }

    pub(super) fn capture(
        world: &mut World,
        hero: Entity,
        id: InstanceHandle,
        origin: GridPosition,
    ) -> Result<Self> {
        let globals = Globals::capture(world)?;
        world.run_system_cached(invalidate)?;
        let mut attributes = Components::hero(world.entity(hero), id, origin);
        let mut characters = HashMap::from([(id, hero)]);
        let mut companions = world.query_filtered::<(EntityRef, &InstanceHandle), (With<CharacterDefinition>, Without<Hero>)>();
        for (other, handle) in companions.iter(world) {
            characters.insert(*handle, other.id());
            attributes.collect(*handle, other);
        }
        let mut floors = Vec::new();
        for root in snapshot::roots(world) {
            let layer = if let Some(cached) = current(world, root) {
                Arc::clone(cached)
            } else {
                let mut components = Components::default();
                let floor = Floor::capture(world, root, &mut components, true)?;
                let layer = Arc::new(Layer { floor, components });
                world
                    .entity_mut(root)
                    .insert(Cached(Some(Arc::clone(&layer))));
                layer
            };
            floors.push((root, layer));
        }
        Ok(Self {
            hero,
            characters,
            attributes,
            floors,
            globals,
        })
    }

    pub(super) fn restore(&self, world: &mut World) -> Result {
        mota_event::clear_events(world);
        world.run_system_cached(invalidate)?;
        let changed: Vec<_> = self
            .floors
            .iter()
            .filter(|(root, layer)| !current(world, *root).is_some_and(|c| Arc::ptr_eq(c, layer)))
            .collect();
        if !changed.is_empty() {
            restore_layers(world, &changed)?;
            // 恢复时的组件写入已经反映在对应版本里，下一步从这里开始检测。
            world.run_system_cached(invalidate)?;
            for (root, layer) in changed {
                world
                    .entity_mut(*root)
                    .insert(Cached(Some(Arc::clone(layer))));
            }
        }
        let current = world.query_filtered::<Entity, With<Hero>>().single(world)?;
        world.entity_mut(current).remove::<(
            HeroControl,
            Pending,
            AutoUndoDefeat,
            mota_control::ControlOwner,
            mota_shop_rules::ShopVisit,
            mota_shop_rules::TradeVisit,
            mota_interaction::StepInteractions,
            mota_movement::WalkStep,
            mota_movement::DirectionKeys,
        )>();
        self.attributes.apply(world, &self.characters)?;
        world.entity_mut(self.hero).insert(HeroControl::Free);
        let root = world
            .get::<ChildOf>(self.hero)
            .ok_or("恢复后勇士没有所属楼层")?
            .parent();
        world.insert_resource(CurrentMap(root));
        let roots: Vec<_> = self.floors.iter().map(|(root, _)| *root).collect();
        self.globals.clone().restore(world, &roots)
    }
}

// 在发生变化的楼层之间重新分配现存对象，保留勇士、楼层根实体和全塔索引。
fn restore_layers(world: &mut World, changed: &[&(Entity, Arc<Layer>)]) -> Result {
    let mut existing = HashMap::new();
    for (root, _) in changed {
        if let Some(children) = world.get::<Children>(*root) {
            for entity in children.iter() {
                if let Some(&id) = world.get::<InstanceHandle>(entity) {
                    existing.insert(id, entity);
                }
            }
        }
    }
    let mut templates = HashMap::new();
    for (root, layer) in changed {
        let mut order = Vec::with_capacity(layer.floor.objects.len());
        let mut objects = HashMap::new();
        for &id in &layer.floor.objects {
            let entity = match existing.remove(&id) {
                Some(entity)
                    if world.get::<mota_battle::MonsterProgress>(entity).is_some()
                        || world.get::<mota_doors::ConvertedDoor>(entity).is_some() =>
                {
                    world.despawn(entity);
                    recover(world, &mut templates, id)?
                }
                Some(entity) => entity,
                None => recover(world, &mut templates, id)?,
            };
            // replace_children 只负责同层排序。先更新父子关系，让对象离开旧楼层或临时场景。
            if world.get::<ChildOf>(entity).map(ChildOf::parent) != Some(*root) {
                world.entity_mut(entity).insert(ChildOf(*root));
            }
            order.push(entity);
            if world.get::<CharacterDefinition>(entity).is_none() {
                objects.insert(id, entity);
            }
        }
        world.entity_mut(*root).replace_children(&order);
        if layer.floor.visited {
            world.entity_mut(*root).insert(Visited);
        } else {
            world.entity_mut(*root).remove::<Visited>();
        }
        layer.components.apply(world, &objects)?;
    }
    // 快进到拾取或战斗之后时，清掉旧位置多出的实体和精灵。
    for entity in existing.into_values() {
        world.despawn(entity);
    }
    for root in templates.into_values() {
        world.despawn(root);
    }
    Ok(())
}

// 仅当需要找回已消失的对象时才展开它的出生楼层。同一层的多个对象共用一次展开。
fn recover(
    world: &mut World,
    templates: &mut HashMap<MapId, Entity>,
    id: InstanceHandle,
) -> Result<Entity> {
    let root = match templates.entry(id.map) {
        std::collections::hash_map::Entry::Occupied(entry) => *entry.get(),
        std::collections::hash_map::Entry::Vacant(entry) => {
            let (definition, _) = world
                .resource::<MapIndex>()
                .map(id.map)
                .ok_or("撤回对象的初始楼层不存在")?;
            *entry.insert(spawn_map(world, id.map, definition)?)
        }
    };
    let source = InstanceHandle {
        is_drop: false,
        ..id
    };
    let entity = world
        .get::<Children>(root)
        .and_then(|children| {
            children
                .iter()
                .find(|&entity| world.get::<InstanceHandle>(entity) == Some(&source))
        })
        .ok_or("撤回对象的初始定义不存在")?;
    if id.is_drop {
        mota_battle::spawn_drop(world, entity)
    } else {
        Ok(entity)
    }
}
