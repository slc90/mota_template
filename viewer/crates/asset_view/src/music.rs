use crate::{audio_list as list, player};
use bevy::prelude::*;
use mota_audio::{LoadedAudio, MusicGroup, MusicInfo};
use std::time::Duration;
use viewer_widgets as ui;

#[derive(Component, Default)]
struct MusicList;
#[derive(Component)]
struct Header;
#[derive(Component)]
pub(super) struct Page;
#[derive(Component)]
pub(super) struct Track {
    pub info: MusicInfo,
    pub audio: Option<LoadedAudio>,
}

pub(super) fn page() -> impl Scene {
    let items = list::list::<MusicList>();
    bsn! {
        Name("MusicPage") template(|_|Ok(Page))
        Node{width:percent(100),height:percent(100),flex_direction:FlexDirection::Column,padding:UiRect::all(px(14)),row_gap:px(6)}
        BackgroundColor(Color::srgb_u8(19,23,32))
        Children[
            template(|_|Ok(Header)) Node{flex_direction:FlexDirection::Column,flex_shrink:0.}
            --
            @{items}
            --
            @player::bar()
        ]
    }
}

pub(super) fn time(duration: Duration) -> String {
    let seconds = duration.as_secs();
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}

pub(super) fn populate(world: &mut World, group: MusicGroup) -> Result {
    let root = world
        .query_filtered::<Entity, With<MusicList>>()
        .single(world)?;
    let header = world
        .query_filtered::<Entity, With<Header>>()
        .single(world)?;
    let mut first = None;
    list::populate(
        world,
        root,
        header,
        "文件大小",
        &group,
        |info| info.audio,
        |c, parent, info, audio| {
            let duration = audio.as_ref().and_then(|a| a.duration);
            let row = ui::button(c, parent, format!("Track({})", info.name), Color::NONE);
            list::cells(
                c,
                row,
                info.name,
                info.audio,
                duration.map(time).unwrap_or_else(|| "—".into()),
            );
            let kb = info.audio.bytes.len() as f64 / 1024.;
            let size = if kb >= 1024. {
                format!("{:.2} MB", kb / 1024.)
            } else {
                format!("{kb:.1} KB")
            };
            list::cell(c, row, size, 120., ui::MUTED);
            c.entity(row).insert(Track { info, audio }).observe(select);
            first.get_or_insert(row);
        },
    );
    world.resource_mut::<player::Player>().selected = first;
    Ok(())
}

fn select(event: On<PointerClick>, mut commands: Commands, mut player: ResMut<player::Player>) {
    if event.button == PointerButton::Primary {
        player.select(&mut commands, event.entity);
    }
}

pub(super) fn highlight(
    player: Res<player::Player>,
    mut rows: Query<(&mut ui::Base, &mut BackgroundColor), With<Track>>,
    mut previous: Local<Option<Entity>>,
) {
    let selected = player.selected;
    if *previous == selected {
        return;
    }
    for id in [*previous, selected].into_iter().flatten() {
        let Ok((mut base, mut background)) = rows.get_mut(id) else {
            continue;
        };
        base.0 = if selected == Some(id) {
            ui::SELECTED
        } else {
            Color::NONE
        };
        background.0 = base.0;
    }
    *previous = selected;
}
