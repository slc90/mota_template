use bevy::prelude::*;
use bevy_widgetry::scroll_area::WidgetryScrollArea;
use mota_audio::EmbeddedAudio;
use mota_group::{Group, GroupEntry};
use std::{collections::HashMap, path::Path, time::Duration};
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

pub(super) fn header(c: &mut Commands, parent: Entity, last: &str) {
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

#[derive(Default)]
pub(super) struct Durations(HashMap<&'static str, Option<Duration>>);

impl Durations {
    pub fn get(&mut self, file: EmbeddedAudio) -> Option<Duration> {
        *self
            .0
            .entry(file.path)
            .or_insert_with(|| match file.duration() {
                Ok(time) => time,
                Err(error) => {
                    tracing::warn!(asset_id=file.path,%error,"无法读取音频时长");
                    None
                }
            })
    }
}

pub(super) fn rows<T: Copy>(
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
