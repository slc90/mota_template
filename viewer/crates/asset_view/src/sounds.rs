use crate::audio_list as list;
use bevy::prelude::*;
use mota_audio::{SoundGroup, SoundInfo};
use viewer_widgets as ui;

#[derive(Component, Default)]
pub(super) struct Effects;
#[derive(Component, Default)]
pub(super) struct Voices;
#[derive(Component)]
struct Header<T: Component>(std::marker::PhantomData<T>);
#[derive(Component)]
struct Sound {
    info: SoundInfo,
    source: Option<Handle<AudioSource>>,
    label: Entity,
    row: Entity,
}
#[derive(Resource, Default)]
struct Audition {
    selected: Option<Entity>,
    playback: Option<Entity>,
    failed: bool,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Audition>().add_systems(Last, update);
}

pub(super) fn page<T: Component + Default>(name: &'static str) -> impl Scene {
    let items = list::list::<T>();
    bsn! {
        Name(name)
        Node{width:percent(100),height:percent(100),flex_direction:FlexDirection::Column,padding:UiRect::all(px(14)),row_gap:px(6)}
        BackgroundColor(Color::srgb_u8(19,23,32))
        Children[
            template(|_|Ok(Header::<T>(std::marker::PhantomData))) Node{flex_direction:FlexDirection::Column,flex_shrink:0.}
            --
            @{items}
        ]
    }
}

pub(super) fn populate<T: Component>(world: &mut World, group: SoundGroup) -> Result {
    let root = world.query_filtered::<Entity, With<T>>().single(world)?;
    let header = world
        .query_filtered::<Entity, With<Header<T>>>()
        .single(world)?;
    list::populate(
        world,
        root,
        header,
        "试听",
        &group,
        |info| info.audio,
        |c, parent, info, audio| {
            let duration = audio
                .as_ref()
                .and_then(|a| a.duration)
                .map(|d| format!("{:.2} 秒", d.as_secs_f64()))
                .unwrap_or_else(|| "—".into());
            let row = c
                .spawn((
                    ChildOf(parent),
                    Name::new(info.name),
                    Node {
                        padding: UiRect::axes(px(10), px(4)),
                        align_items: AlignItems::Center,
                        column_gap: px(8),
                        flex_shrink: 0.,
                        ..default()
                    },
                    BackgroundColor(Color::NONE),
                ))
                .id();
            list::cells(c, row, info.name, info.audio, duration);
            let slot = c
                .spawn((
                    ChildOf(row),
                    Node {
                        width: px(120),
                        flex_shrink: 0.,
                        ..default()
                    },
                ))
                .id();
            let button = ui::button(c, slot, "PlaySound", ui::SELECTED);
            let label = ui::text(c, button, "试听", 15., ui::INK);
            c.entity(button)
                .insert(Sound {
                    info,
                    source: audio.map(|a| a.source),
                    label,
                    row,
                })
                .observe(play);
        },
    );
    Ok(())
}

fn play(
    e: On<PointerClick>,
    rows: Query<&Sound>,
    mut commands: Commands,
    mut state: ResMut<Audition>,
) -> Result {
    if e.button != PointerButton::Primary {
        return Ok(());
    }
    let sound = rows.get(e.entity)?;
    state.selected = Some(e.entity);
    if let Some(id) = state.playback.take() {
        commands.entity(id).try_despawn();
    }
    state.playback = sound.source.as_ref().map(|source| {
        commands
            .spawn((AudioPlayer::new(source.clone()), PlaybackSettings::DESPAWN))
            .id()
    });
    state.failed = state.playback.is_none();
    Ok(())
}

fn update(
    mut commands: Commands,
    players: Query<Has<AudioSink>, With<AudioPlayer>>,
    mut state: ResMut<Audition>,
    nodes: Query<&ComputedNode>,
    buttons: Query<(Entity, &Sound)>,
    mut colors: Query<&mut BackgroundColor>,
    mut labels: Query<&mut Text>,
) -> Result {
    if let Some(id) = state.playback {
        match players.get(id) {
            Ok(false) => {
                commands.entity(id).despawn();
                state.playback = None;
                state.failed = true;
                if let Some(selected) = state.selected {
                    let (_, sound) = buttons.get(selected)?;
                    tracing::warn!(
                        category = "audition",
                        asset_id = sound.info.audio.path,
                        "未能创建试听通道"
                    );
                }
            }
            Ok(true)
                if state.selected.is_some_and(|button| {
                    nodes
                        .get(button)
                        .is_ok_and(|node| node.size().min_element() <= 0.)
                }) =>
            {
                commands.entity(id).despawn();
                state.playback = None;
            }
            Ok(true) => {}
            Err(_) => state.playback = None,
        }
    }
    if state.is_changed() {
        for (id, sound) in &buttons {
            let selected = Some(id) == state.selected;
            colors.get_mut(sound.row)?.0 = if selected { ui::TILE } else { Color::NONE };
            labels.get_mut(sound.label)?.0 = if selected && state.failed {
                "播放失败"
            } else if selected && state.playback.is_some() {
                "重播"
            } else {
                "试听"
            }
            .into();
        }
    }
    Ok(())
}
