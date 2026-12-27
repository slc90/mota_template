use super::{browser::Selection, ui};
use bevy::prelude::*;
use std::any::TypeId;
use viewer_event_catalog::{EventCatalog, ShowEvent};

#[derive(Component)]
pub(super) struct Tree;
#[derive(Component)]
pub(super) struct Item(TypeId);

pub(super) fn build(world: &mut World) -> Result {
    let tree = world.query_filtered::<Entity, With<Tree>>().single(world)?;
    world.resource_scope(|world, catalog: Mut<EventCatalog>| {
        let mut c = world.commands();
        for (group, ids) in &catalog.groups {
            let body = ui::folder(&mut c, tree, format!("EventFolder({group})"), group);
            for &id in ids {
                if let Some(entry) = catalog.get(id) {
                    let row = ui::button(
                        &mut c,
                        body,
                        format!("EventItem({})", entry.title),
                        Color::NONE,
                    );
                    c.spawn((
                        ChildOf(row),
                        Node {
                            width: px(9),
                            height: px(9),
                            margin: UiRect::horizontal(px(3)),
                            border: UiRect::all(px(1.5)),
                            ..default()
                        },
                        BorderColor::all(ui::BLUE),
                        UiTransform::from_rotation(Rot2::degrees(45.)),
                        Pickable::IGNORE,
                    ));
                    ui::text(&mut c, row, entry.title, 15., ui::INK);
                    c.entity(row).insert(Item(id)).observe(choose);
                }
            }
        }
    });
    world.flush();
    Ok(())
}
fn choose(e: On<PointerClick>, items: Query<&Item>, mut c: Commands) -> Result {
    if e.button == PointerButton::Primary {
        c.trigger(ShowEvent {
            event: items.get(e.entity)?.0,
            node: 0,
        });
    }
    Ok(())
}
pub(super) fn refresh(
    selection: Res<Selection>,
    mut rows: Query<(&Item, &mut ui::Base, &mut BackgroundColor)>,
) {
    for (item, mut base, mut color) in &mut rows {
        base.0 = if selection.0.is_some_and(|s| s.event == item.0) {
            ui::SELECTED
        } else {
            Color::NONE
        };
        color.0 = base.0;
    }
}
