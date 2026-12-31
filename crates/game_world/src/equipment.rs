use crate::{Step, undo};
use bevy::prelude::*;
use mota_inventory::{Equipped, GearChange, Inventory};

/// 菜单与回放共用单件装备的穿脱规则，只有游玩时记录撤回点和录像步骤。
pub fn change_gear(world: &mut World, hero: Entity, change: GearChange) -> Result {
    undo::menu_action(
        world,
        hero,
        Step::ChangeGear(change),
        mota_settings::undo::EQUIPMENT,
        |world| {
            let (mut equipped, mut bag) = world
                .query::<(&mut Equipped, &mut Inventory)>()
                .get_mut(world, hero)?;
            change.apply(&mut equipped, &mut bag)
        },
    )
}
