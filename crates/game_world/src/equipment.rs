use crate::{Recording, Route, Step, undo};
use bevy::prelude::*;
use mota_inventory::{Equipped, GearChange, Inventory};

/// 菜单与回放共用单件装备的穿脱规则，只有游玩时记录撤回点和录像步骤。
pub fn change_gear(world: &mut World, hero: Entity, change: GearChange) -> Result {
    if !world.contains_resource::<Route>() {
        if mota_settings::undo::EQUIPMENT {
            undo::record_current(world, hero)?;
        }
        if let Some(mut recording) = world.get_resource_mut::<Recording>() {
            recording.menu_action(Step::ChangeGear(change), mota_settings::undo::EQUIPMENT);
        }
    }
    let (mut equipped, mut bag) = world
        .query::<(&mut Equipped, &mut Inventory)>()
        .get_mut(world, hero)?;
    change.apply(&mut equipped, &mut bag)
}
