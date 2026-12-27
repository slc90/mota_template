use crate::audio_list as list;
use bevy::prelude::*;
use mota_audio::{AudioOutput, Playback, SoundGroup, SoundInfo};
use viewer_widgets as ui;

#[derive(Component, Default)]
struct SoundList;
#[derive(Component)]
struct Header;
#[derive(Component)]
struct Page;
#[derive(Component)]
struct Sound {
    info: SoundInfo,
    label: Entity,
    row: Entity,
}
#[derive(Resource, Default)]
struct Audition {
    selected: Option<Entity>,
    playback: Option<Playback>,
    failed: bool,
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Audition>().add_systems(Update, update);
}

pub(super) fn page() -> impl Scene {
    let items = list::list::<SoundList>();
    bsn! {
        Name("SoundPage") template(|_|Ok(Page))
        Node{width:percent(100),height:percent(100),flex_direction:FlexDirection::Column,padding:UiRect::all(px(14)),row_gap:px(6)}
        BackgroundColor(Color::srgb_u8(19,23,32))
        Children[
            template(|_|Ok(Header)) Node{flex_direction:FlexDirection::Column,flex_shrink:0.}
            --
            @{items}
        ]
    }
}

pub(super) fn populate(world: &mut World, group: SoundGroup) -> Result {
    let root = world
        .query_filtered::<Entity, With<SoundList>>()
        .single(world)?;
    let header = world
        .query_filtered::<Entity, With<Header>>()
        .single(world)?;
    let mut c = world.commands();
    list::header(&mut c, header, "试听");
    let mut durations = list::Durations::default();
    list::rows(&mut c, root, &group, &mut |c, parent, info| {
        let duration = durations
            .get(info.audio)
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
            .insert(Sound { info, label, row })
            .observe(play);
    });
    world.flush();
    Ok(())
}

fn play(
    e: On<PointerClick>,
    rows: Query<&Sound>,
    mut output: ResMut<AudioOutput>,
    mut state: ResMut<Audition>,
) -> Result {
    if e.button != PointerButton::Primary {
        return Ok(());
    }
    let sound = rows.get(e.entity)?.info;
    state.selected = Some(e.entity);
    state.playback = None;
    match output.sound(sound) {
        Ok(playback) => {
            state.playback = Some(playback);
            state.failed = false;
        }
        Err(error) => {
            tracing::warn!(asset_id=sound.audio.path,%error,"无法试听音效");
            state.failed = true;
        }
    }
    Ok(())
}

fn update(
    mut state: ResMut<Audition>,
    page: Single<&ComputedNode, With<Page>>,
    buttons: Query<(Entity, &Sound)>,
    mut colors: Query<&mut BackgroundColor>,
    mut labels: Query<&mut Text>,
) -> Result {
    if state
        .playback
        .as_ref()
        .is_some_and(|p| p.finished() || page.size().min_element() <= 0.)
    {
        state.playback = None;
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
