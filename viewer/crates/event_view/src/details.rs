use super::{browser::Selection, ui};
use bevy::prelude::*;
use mota_map_index::MapIndex;
use viewer_event_catalog::{EventCatalog, Kind, ShowEvent, ShowObject};

#[derive(Component)]
pub(super) struct Body;

pub(super) fn refresh(
    mut c: Commands,
    body: Single<Entity, With<Body>>,
    selection: Res<Selection>,
    catalog: Res<EventCatalog>,
    maps: Res<MapIndex>,
) {
    let root = *body;
    c.entity(root).despawn_children();
    let Some(s) = selection.0 else { return };
    let Some(item) = catalog
        .get(s.event)
        .and_then(|entry| entry.nodes.get(s.node))
    else {
        return;
    };
    let label = match item.kind {
        Kind::Entry => "事件入口",
        Kind::Action => "执行行为",
        Kind::Check => "条件判断",
        Kind::Wait => "等待条件",
    };
    let card = ui::column(&mut c, root);
    ui::text(&mut c, card, label, 14., ui::BLUE);
    ui::text(&mut c, card, &item.title, 17., ui::INK);
    if let Some(voice) = item.voice {
        let button = ui::button(&mut c, card, "PlayDialogue", ui::SELECTED);
        ui::text(&mut c, button, "试听语音", 15., ui::INK);
        c.entity(button).insert(Clip(voice)).observe(audition);
    }
    if item.kind == Kind::Entry && !item.details.is_empty() {
        ui::text(&mut c, root, "触发条件", 15., ui::MUTED);
        for (i, description) in item.details.iter().enumerate() {
            if i > 0 {
                ui::text(&mut c, root, "或者", 15., ui::MUTED);
            }
            let panel = ui::column(&mut c, root);
            ui::text(&mut c, panel, description, 15., ui::INK);
        }
    } else {
        for description in &item.details {
            ui::text(&mut c, card, description, 15., ui::INK);
        }
    }
    if !item.objects.is_empty() {
        ui::text(
            &mut c,
            root,
            if item.kind == Kind::Action {
                "目标对象"
            } else {
                "触发对象"
            },
            15.,
            ui::MUTED,
        );
    }
    for &id in &item.objects {
        let Some(obj) = maps.get(id) else { continue };
        let card = ui::column(&mut c, root);
        ui::text(&mut c, card, &obj.name, 16., ui::INK);
        ui::text(
            &mut c,
            card,
            maps.path(id.map).unwrap_or_default(),
            14.,
            ui::MUTED,
        );
        let button = ui::button(&mut c, card, "LocateObject", ui::SELECTED);
        ui::text(&mut c, button, "在地图中查看", 15., ui::INK);
        c.entity(button)
            .observe(move |e: On<PointerClick>, mut c: Commands| {
                if e.button == PointerButton::Primary {
                    c.trigger(ShowObject(id));
                }
            });
    }
    for &event in &item.links {
        if let Some(entry) = catalog.get(event) {
            let button = ui::button(&mut c, root, "NextEvent", ui::SELECTED);
            ui::text(
                &mut c,
                button,
                format!("查看事件 · {}", entry.title),
                15.,
                ui::INK,
            );
            c.entity(button)
                .observe(move |e: On<PointerClick>, mut c: Commands| {
                    if e.button == PointerButton::Primary {
                        c.trigger(ShowEvent { event, node: 0 });
                    }
                });
        }
    }
}

#[derive(Component)]
struct Clip(mota_audio::EmbeddedAudio);

#[derive(Component)]
pub(super) struct Audition;

fn audition(
    click: On<PointerClick>,
    clips: Query<&Clip>,
    mut c: Commands,
    mut assets: ResMut<Assets<AudioSource>>,
    playing: Query<Entity, With<Audition>>,
) -> Result {
    if click.button != PointerButton::Primary {
        return Ok(());
    }
    let clip = clips.get(click.entity)?.0;
    for id in &playing {
        c.entity(id).try_despawn();
    }
    match clip.load(&mut assets) {
        Ok(loaded) => {
            c.spawn((
                Name::new(clip.path),
                ChildOf(click.entity),
                Audition,
                AudioPlayer::new(loaded.source),
                PlaybackSettings::DESPAWN,
            ));
        }
        Err(error) => tracing::warn!(asset_id=clip.path,%error,"无法试听台词"),
    }
    Ok(())
}

pub(super) fn stop_hidden(
    mut c: Commands,
    nodes: Query<&ComputedNode>,
    playing: Query<(Entity, &ChildOf), With<Audition>>,
) {
    for (id, button) in &playing {
        if nodes
            .get(button.parent())
            .is_ok_and(|node| node.size().min_element() <= 0.)
        {
            c.entity(id).try_despawn();
        }
    }
}
