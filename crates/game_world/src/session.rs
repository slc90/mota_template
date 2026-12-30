use bevy::prelude::*;
use mota_attributes::*;
use mota_characters::{CharacterDefinition, Hero, Joined};
use mota_control::{HeroControl, MenuAccess};
use mota_dialogue::DialogueQueue;
use mota_game_audio::BackgroundMusic;
use mota_grid::MapSize;
use mota_inventory::{Equipped, Inventory};
use mota_map::MapDefinition;
use mota_map_index::{CurrentMap, MapId, MapIndex};
use mota_maps::START_MAP;
use mota_shop_rules::ShopPurchases;
use mota_travel::{PendingTravel, Visited};

/// 从工程指定的起始地图创建新的一局。
pub fn start(world: &mut World) -> Result {
    let (index, roots) = MapIndex::spawn_all(world, &mota_maps::maps())?;
    let hero = match open_start(world, &index, &roots, START_MAP) {
        Ok(hero) => hero,
        Err(error) => {
            for root in roots {
                world.despawn(root);
            }
            return Err(error);
        }
    };
    begin_game(world, hero);
    world.insert_resource(index);
    world.trigger(mota_travel::MapEntered(world.resource::<CurrentMap>().0));
    Ok(())
}

/// 校验开局操控的勇士并确定起始楼层。
fn open_start(
    world: &mut World,
    index: &MapIndex,
    roots: &[Entity],
    start: &'static MapDefinition,
) -> Result<Entity> {
    let id = index
        .id(start)
        .ok_or_else(|| format!("起始地图「{}」未登记", start.name))?;
    let root = *roots.get(id.0).ok_or("起始地图缺少根实体")?;
    let (hero, parent) = world
        .query_filtered::<(Entity, &ChildOf), With<Hero>>()
        .single(world)
        .map_err(|_| "应指定一名开局操控的勇士")?;
    if parent.parent() != root {
        return Err(format!("勇士应放置在起始地图「{}」", start.name).into());
    }
    if world
        .query::<(
            &Level,
            &Health,
            &Attack,
            &Defense,
            &Shield,
            &Experience,
            &Gold,
        )>()
        .get(world, hero)
        .is_err()
    {
        return Err("起始地图的勇士缺少初始属性".into());
    }

    world.entity_mut(root).insert(Visited);
    world.insert_resource(CurrentMap(root));
    tracing::info!(map_id = id.0, map_name = start.name, "已进入起始地图");
    Ok(hero)
}

/// 为新游戏建立勇士的操作状态、背包和各项全局状态。
fn begin_game(world: &mut World, hero: Entity) {
    let mut characters = world.query::<(Entity, &CharacterDefinition)>();
    let roster: Vec<_> = characters
        .iter(world)
        .map(|(id, definition)| (id, definition.skills))
        .collect();
    for (id, skills) in roster {
        world
            .entity_mut(id)
            .insert((Equipped::default(), mota_battle::BattleSkills::from(skills)));
        if id != hero {
            world.entity_mut(id).remove::<Gold>();
        }
    }
    world
        .entity_mut(hero)
        .insert((Joined, HeroControl::Free, Inventory::default()));
    world.insert_resource(MenuAccess::Allowed);
    world.insert_resource(BackgroundMusic::default());
    world.insert_resource(ShopPurchases::default());
    world.insert_resource(DialogueQueue::default());
    world.insert_resource(PendingTravel::default());
}

/// 结束本局，随各层根实体一起清理地图对象和勇士。
pub fn clear(world: &mut World) {
    world.remove_resource::<crate::Route>();
    world.remove_resource::<crate::Recording>();
    world.remove_resource::<crate::UndoHistory>();
    mota_event::clear_events(world);
    let roots: Vec<_> = world
        .query_filtered::<Entity, (With<MapId>, With<MapSize>)>()
        .iter(world)
        .collect();
    for root in roots {
        world.despawn(root);
    }
    world.remove_resource::<CurrentMap>();
    world.remove_resource::<MapIndex>();
    world.remove_resource::<MenuAccess>();
    world.remove_resource::<BackgroundMusic>();
    world.remove_resource::<ShopPurchases>();
    world.remove_resource::<DialogueQueue>();
    world.remove_resource::<PendingTravel>();
}
