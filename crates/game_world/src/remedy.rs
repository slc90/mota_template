use crate::{Recording, Route, undo};
use bevy::prelude::*;
use mota_inventory::Treatment;
use mota_items::Remedy;

/// 菜单和回放共用用药规则。只有游玩时成功用药才产生撤回记录和录像步骤。
pub fn use_remedy(world: &mut World, hero: Entity, kind: Remedy) -> Result<bool> {
    let Some(treatment) = Treatment::prepare(world.entity(hero), kind) else {
        return Ok(false);
    };
    if !world.contains_resource::<Route>() {
        undo::record_current(world, hero)?;
        if let Some(mut recording) = world.get_resource_mut::<Recording>() {
            recording.menu_action(crate::Step::UseRemedy(kind), true);
        }
    }
    treatment.apply(world.entity_mut(hero))?;
    Ok(true)
}
