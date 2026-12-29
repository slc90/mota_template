use bevy::prelude::*;
use mota_map_index::CurrentMap;
use mota_map_render::{hide_map, show_map};
use player_lifecycle::Screen;

/// 在下一次按键或换层事件之前撤下旧预览。保留原层精灵，取消时恢复原动画帧。
pub fn sync_preview(world: &mut World, mut previous: Local<Option<Entity>>) -> Result {
    let Some(&CurrentMap(current)) = world.get_resource::<CurrentMap>() else {
        return Ok(());
    };
    let selected = world.resource::<Screen>().displayed_map(current);
    let next = (selected != current).then_some(selected);
    if *previous == next {
        return Ok(());
    }
    if let Some(old) = previous.take() {
        hide_map(world, old);
        world.entity_mut(current).insert(Visibility::Inherited);
    }
    if let Some(root) = next {
        if let Err(error) = show_map(world, root) {
            *world.resource_mut::<Screen>() = Screen::Playing;
            return Err(format!(
                "无法预览楼层「{}」：{error}",
                world.get::<Name>(root).map_or("未知", Name::as_str)
            )
            .into());
        }
        world.entity_mut(current).insert(Visibility::Hidden);
        *previous = Some(root);
    }
    Ok(())
}
