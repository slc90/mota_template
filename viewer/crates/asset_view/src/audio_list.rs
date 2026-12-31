use bevy::prelude::*;
use bevy_widgetry::scroll_area::WidgetryScrollArea;
use mota_group::{Group, GroupEntry};
use std::path::Path;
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
) -> Entity {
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
    id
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

pub(super) fn populate<T: Copy>(
    world: &mut World,
    root: Entity,
    heading: Entity,
    last: &str,
    group: &Group<T>,
    mut render: impl FnMut(&mut Commands, Entity, T),
) {
    let mut c = world.commands();
    header(&mut c, heading, last);
    rows(&mut c, root, group, &mut render);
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

pub(super) fn cells(c: &mut Commands, row: Entity, name: &'static str, path: &str) -> Entity {
    cell(c, row, name, 0., ui::INK);
    let ext = Path::new(path)
        .extension()
        .unwrap_or_default()
        .to_string_lossy()
        .to_uppercase();
    cell(c, row, ext, 112., ui::MUTED);
    cell(c, row, "—", 140., ui::MUTED)
}

// 列表行首次进入可见区域时读取文件信息。折叠的分组和屏幕外的台词不打开文件。
#[derive(Component)]
pub(super) enum Pending {
    Clip(mota_audio::AudioClip),
    Music { row: Entity, size: Entity },
}

pub(super) fn metadata(
    mut c: Commands,
    mut tracks: Query<&mut crate::music::Track>,
    mut texts: Query<&mut Text>,
    cells: Query<
        (
            Entity,
            &Pending,
            &ComputedNode,
            &UiGlobalTransform,
            Option<&bevy::ui::CalculatedClip>,
        ),
        Or<(
            Changed<ComputedNode>,
            Changed<UiGlobalTransform>,
            Changed<bevy::ui::CalculatedClip>,
        )>,
    >,
) -> Result {
    for (id, pending, node, transform, clip) in &cells {
        if node.size().min_element() <= 0.
            || clip.is_some_and(|clip| !clip.contains_point(transform.translation))
        {
            continue;
        }
        c.entity(id).remove::<Pending>();
        match *pending {
            Pending::Clip(audio) => match audio.duration() {
                Ok(Some(time)) => texts.get_mut(id)?.0 = format!("{:.2} 秒", time.as_secs_f64()),
                Ok(None) => {}
                Err(error) => tracing::warn!(asset_id = audio.path, %error, "无法读取音频时长"),
            },
            Pending::Music { row, size } => {
                let mut track = tracks.get_mut(row)?;
                match track.info.metadata() {
                    Ok((bytes, duration)) => {
                        track.duration = duration;
                        if let Some(time) = duration {
                            texts.get_mut(id)?.0 = crate::music::time(time);
                        }
                        let kb = bytes as f64 / 1024.;
                        texts.get_mut(size)?.0 = if kb >= 1024. {
                            format!("{:.2} MB", kb / 1024.)
                        } else {
                            format!("{kb:.1} KB")
                        };
                    }
                    Err(error) => {
                        tracing::warn!(asset_id = track.info.path, %error, "无法读取音乐信息")
                    }
                }
            }
        }
    }
    Ok(())
}
