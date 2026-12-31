use crate::{Step, undo};
use bevy::prelude::*;
use mota_inventory::Treatment;
use mota_items::Remedy;

/// 菜单和回放共用用药规则。只有游玩时成功用药才产生撤回记录和录像步骤。
pub fn use_remedy(world: &mut World, hero: Entity, kind: Remedy) -> Result<bool> {
    let Some(treatment) = Treatment::prepare(world.entity(hero), kind) else {
        return Ok(false);
    };
    undo::menu_action(world, hero, Step::UseRemedy(kind), true, |world| {
        treatment.apply(world.entity_mut(hero))
    })?;
    Ok(true)
}
