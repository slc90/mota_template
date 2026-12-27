use bevy::prelude::*;
use bevy_widgetry::scroll_area::WidgetryScrollArea;
use mota_audio::{EmbeddedAudio, LoadedAudio};
use mota_group::{Group, GroupEntry};
use std::{collections::HashMap, path::Path};
use viewer_widgets as ui;

pub(super) fn list<M: Component + Default>() -> impl Scene {
    bsn! {
        @WidgetryScrollArea {
            @children:bsn_list!{
                template(|_| Ok(M::default()))
                Node { width:percent(100),flex_shrink:0.,flex_direction:FlexDirection::Column,row_gap:px(4) }
            }
        }
        Node {flex_grow:1.,flex_basis:px(0),min_height:px(0),min_width:px(0)}
    }
}

pub(super) fn cell(
    c: &mut Commands,
    row: Entity,
    label: impl Into<String>,
    width: f32,
    color: Color,
) {
    let id = ui::text(c, row, label, 16., color);
    c.entity(id).insert(if width == 0. {
        Node {
            flex_grow: 1.,
            flex_basis: px(0),
            min_width: px(0),
            ..default()
        }
    } else {
        Node {
            width: px(width),
            flex_shrink: 0.,
            ..default()
        }
    });
}

fn header(c: &mut Commands, parent: Entity, last: &str) {
    let row = c
        .spawn((
            ChildOf(parent),
            Node {
                padding: UiRect::axes(px(10), px(12)),
                column_gap: px(8),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(ui::PANEL),
        ))
        .id();
    for (title, width) in [("名称", 0.), ("格式", 112.), ("时长", 140.), (last, 120.)] {
        cell(c, row, title, width, ui::MUTED);
    }
}

// 每个类别单独缓存，音乐和音效可以使用相同的相对路径。
pub(super) fn populate<T: Copy>(
    world: &mut World,
    root: Entity,
    heading: Entity,
    last: &str,
    group: &Group<T>,
    file: impl Fn(T) -> EmbeddedAudio,
    mut render: impl FnMut(&mut Commands, Entity, T, Option<LoadedAudio>),
) {
    world.resource_scope(|world, mut assets: Mut<Assets<AudioSource>>| {
        let mut cache = HashMap::new();
        let mut c = world.commands();
        header(&mut c, heading, last);
        rows(&mut c, root, group, &mut |c, parent, item| {
            let audio = file(item);
            let loaded = cache
                .entry(audio.path)
                .or_insert_with(|| match audio.load(&mut assets) {
                    Ok(loaded) => Some(loaded),
                    Err(error) => {
                        tracing::warn!(
                            category = group.name,
                            asset_id = audio.path,
                            %error,
                            "无法加载音频"
                        );
                        None
                    }
                });
            render(c, parent, item, loaded.clone());
        });
    });
    world.flush();
}

fn rows<T: Copy>(
    c: &mut Commands,
    parent: Entity,
    group: &Group<T>,
    render: &mut impl FnMut(&mut Commands, Entity, T),
) {
    for entry in &group.entries {
        match entry {
            GroupEntry::Group(child) => {
                let body = ui::folder(c, parent, format!("AudioGroup({})", child.name), child.name);
                rows(c, body, child, render);
            }
            GroupEntry::Item(item) => render(c, parent, *item),
        }
    }
}

pub(super) fn cells(
    c: &mut Commands,
    row: Entity,
    name: &'static str,
    file: EmbeddedAudio,
    time: String,
) {
    cell(c, row, name, 0., ui::INK);
    let ext = Path::new(file.path)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_uppercase();
    cell(c, row, ext, 112., ui::MUTED);
    cell(c, row, time, 140., ui::MUTED);
}
