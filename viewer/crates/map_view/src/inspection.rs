mod objects;
mod rows;

use crate::{
    scene,
    state::{OpenMap, SelectedCell},
};
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::{
    collapsible::WidgetryCollapsiblePlugin, scroll_area::WidgetryScrollArea, text::WidgetryText,
};
use mota_details::DetailRegistry;
use mota_grid::MapSize;

#[derive(Component)]
struct Body;

pub(super) fn install(app: &mut App) {
    app.init_resource::<DetailRegistry>()
        .add_plugins(WidgetryCollapsiblePlugin)
        .add_systems(
            Update,
            refresh
                .after(scene::open_selected)
                .run_if(resource_changed::<SelectedCell>),
        );
}

pub(super) fn content() -> impl Scene {
    bsn! {
        template(|_| Ok(Body))
        Node { flex_grow: 1., min_width: px(0), flex_direction: FlexDirection::Column,
            padding: UiRect::all(px(8)), row_gap: px(8) }
    }
}

fn refresh(world: &mut World) -> Result {
    let Some(map) = world.get_resource::<OpenMap>() else {
        return Ok(());
    };
    let mut items: Vec<Box<dyn Scene>> = Vec::new();
    let selected = world.resource::<SelectedCell>();
    let title = if let Some(cell) = &selected.position {
        for (index, object) in objects::at(world, map.root, cell).into_iter().enumerate() {
            let expanded = selected
                .focus
                .map_or(index == 0, |id| object.handle == Some(id));
            items.push(rows::object(object, expanded));
        }
        format!("方格 ({}, {})", cell.x, cell.y)
    } else {
        let size = world.get::<MapSize>(map.root).ok_or("地图缺少尺寸")?;
        items.push(Box::new(rows::field("地图名称", map.name.to_owned())));
        items.push(Box::new(rows::field(
            "地图尺寸",
            format!("{} × {}", size.width, size.height),
        )));
        "地图信息".to_owned()
    };

    let body = world.query_filtered::<Entity, With<Body>>().single(world)?;
    world.entity_mut(body).despawn_children();
    let heading = world
        .spawn_scene(bsn! {
            Text(title) WidgetryText TextFont {font_size: FontSize::Px(18.)}
            Node {margin: UiRect::axes(px(10), px(6))}
        })?
        .id();
    let list = world.spawn_scene(bsn! {
        @WidgetryScrollArea {
            @children: bsn_list! {
                Node {width: percent(100), flex_direction: FlexDirection::Column, row_gap: px(6), flex_shrink: 0.}
                Children [{items}]
            }
        }
        Node {flex_grow: 1., min_height: px(0), min_width: px(0)}
    })?.id();
    world.entity_mut(body).add_children(&[heading, list]);
    Ok(())
}
