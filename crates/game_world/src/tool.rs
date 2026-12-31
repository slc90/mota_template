use crate::{Step, ToolUse, undo};
use bevy::prelude::*;

/// 菜单和回放共用的执行入口。范围道具和后续联动只占一次撤回。
pub fn use_tool(world: &mut World, action: ToolUse) -> Result {
    undo::menu_action(
        world,
        action.hero(),
        Step::UseTool(action.kind()),
        true,
        |world| action.apply(world),
    )
}
