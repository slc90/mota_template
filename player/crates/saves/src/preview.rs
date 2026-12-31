use crate::input::Selection;
use bevy::prelude::*;
use mota_characters::{CharacterDefinition, Facing, Hero, Joined, PARTY_MODE};
use mota_grid::{GridPosition, MapSize};
use mota_map_index::CurrentMap;
use mota_map_render::CellSize;
use player_lifecycle::{Screen, SlotState};
use player_map_scene::PreviewFocus;
use player_status_bar::PreviewStatus;

pub(super) struct Preview {
    slot: u16,
    root: Entity,
    hidden: Option<Entity>,
}

// 只在切换档位时重建画面。开关失败提示不会影响预览。
pub(super) fn sync(world: &mut World, mut shown: Local<Option<Preview>>) {
    let selected = match *world.resource::<Screen>() {
        Screen::Records(page) if page.state == SlotState::Saved => Some(page.slot),
        _ => None,
    };
    if shown.as_ref().map(|p| p.slot) == selected {
        return;
    }
    if let Some(previous) = shown.take() {
        world.despawn(previous.root);
        world.remove_resource::<PreviewFocus>();
        world.remove_resource::<PreviewStatus>();
        // 读档成功后原来的楼层已被销毁。
        if let Some(map) = previous.hidden
            && let Some(mut visibility) = world.get_mut::<Visibility>(map)
        {
            *visibility = Visibility::Inherited;
        }
    }
    if let Some(slot) = selected {
        match show(world, slot) {
            Ok(preview) => *shown = Some(preview),
            Err(error) => {
                tracing::error!(slot, %error, "无法显示存档预览");
                world.resource_mut::<Selection>().saved = None;
                if let Screen::Records(page) = world.resource_mut::<Screen>().as_mut() {
                    page.state = SlotState::Unreadable;
                }
            }
        }
    }
}

fn show(world: &mut World, slot: u16) -> Result<Preview> {
    let saved = world
        .resource::<Selection>()
        .saved
        .as_ref()
        .ok_or("没有选中的存档")?;
    let mut source = saved.snapshot.inspect(world.resource::<AssetServer>())?;
    let map = source.resource::<CurrentMap>().0;
    let hero = source
        .query_filtered::<EntityRef, With<Hero>>()
        .single(&source)?;
    let floor = source.entity(map);
    let status = PreviewStatus::new(
        floor.get::<Name>().ok_or("楼层缺少名称")?,
        hero,
        world.resource::<mota_image::LoadedImages>(),
    )?;
    let focus = PreviewFocus(
        floor.get::<MapSize>().ok_or("楼层缺少尺寸")?.clone(),
        hero.get::<GridPosition>().ok_or("勇士缺少位置")?.clone(),
    );

    let (root, sprites) = mota_map_render::show_still(world, &source, map)?;
    let cell = CellSize(world.resource::<CellSize>().0);
    if world
        .resource::<player_config::PlayerConfig>()
        .show_walk_damage
    {
        player_map_overlay::show_walk_preview(
            &mut world.commands(),
            &source,
            map,
            hero,
            root,
            &cell,
        );
    }
    for (original, sprite) in sprites {
        let object = source.entity(original);
        if let Some(definition) = object.get::<CharacterDefinition>() {
            if let Some(mut image) = world.get_mut::<Sprite>(sprite) {
                if original != hero.id() {
                    image
                        .color
                        .set_alpha(PARTY_MODE.companion_alpha(object.contains::<Joined>()));
                }
                if let Some(atlas) = image.texture_atlas.as_mut() {
                    atlas.index = definition.frame(*object.components::<&Facing>(), 0);
                }
            }
        } else {
            player_map_overlay::show_preview(
                &mut world.commands(),
                &cell,
                hero,
                source.entity(original),
                sprite,
            );
        }
    }
    let hidden = world.get_resource::<CurrentMap>().map(|map| map.0);
    if let Some(map) = hidden {
        world.entity_mut(map).insert(Visibility::Hidden);
    }
    world.insert_resource(status);
    world.insert_resource(focus);
    Ok(Preview { slot, root, hidden })
}
