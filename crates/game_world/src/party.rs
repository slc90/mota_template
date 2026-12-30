use crate::{Recording, Step};
use bevy::prelude::*;
use mota_attributes::Gold;
use mota_characters::{Facing, Hero, Joined, PARTY_MODE, PartyMode};
use mota_control::HeroControl;
use mota_grid::GridPosition;
use mota_inventory::Inventory;
use mota_map_index::{CurrentMap, InstanceHandle};

/// 切换到已加入的角色。玩家选择和录像步骤都使用出生地图上的实例句柄。
pub fn switch_hero(world: &mut World, target: InstanceHandle) -> Result<Entity> {
    let current = world.query_filtered::<Entity, With<Hero>>().single(world)?;
    let next = world
        .query_filtered::<(Entity, &InstanceHandle), With<Joined>>()
        .iter(world)
        .find_map(|(entity, &id)| (id == target).then_some(entity))
        .ok_or("要切换的勇士尚未加入")?;
    if next == current {
        return Ok(current);
    }
    match PARTY_MODE {
        PartyMode::Together => {
            // 同行时只按当前角色的位置行动，换人时交接所在楼层、方格和朝向。
            let root = world.resource::<CurrentMap>().0;
            let (position, &facing) = world
                .entity(current)
                .components::<(&GridPosition, &Facing)>();
            let position = position.clone();
            world
                .entity_mut(next)
                .insert((ChildOf(root), position, facing));
        }
        PartyMode::Independent { .. } => {
            let root = world.entity(next).components::<&ChildOf>().parent();
            mota_travel::focus_map(world, root)?;
        }
    }
    // 全队只有一份背包和金币。只有当前操控者持有这组组件。
    let mut old = world.entity_mut(current);
    old.remove::<(Hero, HeroControl, mota_movement::DirectionKeys)>();
    let shared = old
        .take::<(Inventory, Gold)>()
        .ok_or("当前勇士缺少背包或金币")?;
    world
        .entity_mut(next)
        .insert((Hero, HeroControl::Free, shared));
    if let Some(mut recording) = world.get_resource_mut::<Recording>() {
        recording.menu_action(Step::SwitchHero(target), false);
    }
    Ok(next)
}
