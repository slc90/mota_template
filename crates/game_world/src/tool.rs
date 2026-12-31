use crate::{Recording, Route, Step, ToolUse, undo};
use bevy::prelude::*;

/// 菜单和回放共用的执行入口。范围道具和后续联动只占一次撤回。
pub fn use_tool(world: &mut World, action: ToolUse) -> Result {
    if !world.contains_resource::<Route>() {
        undo::record_current(world, action.hero())?;
        if let Some(mut recording) = world.get_resource_mut::<Recording>() {
            recording.menu_action(Step::UseTool(action.kind()), true);
        }
    }
    action.apply(world)
}
