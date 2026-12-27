use super::{browser::Selection, ui};
use bevy::prelude::*;
use std::any::TypeId;
use viewer_event_catalog::{EventCatalog, ShowEvent};

#[derive(Component)]
pub(super) struct Tree;
#[derive(Component)]
struct Branch {
    body: Entity,
    arrow: Entity,
}
#[derive(Component)]
pub(super) struct Item(TypeId);

pub(super) fn build(world: &mut World) -> Result {
    let tree = world.query_filtered::<Entity, With<Tree>>().single(world)?;
    world.resource_scope(|world, catalog: Mut<EventCatalog>| {
        let mut c = world.commands();
        for (group, ids) in &catalog.groups {
            let header = ui::button(&mut c, tree, format!("EventFolder({group})"), Color::NONE);
            let arrow = ui::text(&mut c, header, "−", 18., ui::MUTED);
            ui::text(&mut c, header, *group, 16., ui::INK);
            let body = c
                .spawn((
                    ChildOf(tree),
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_shrink: 0.,
                        row_gap: px(3),
                        margin: UiRect::left(px(15)),
                        ..default()
                    },
                ))
                .id();
            c.entity(header)
                .insert(Branch { body, arrow })
                .observe(toggle);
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
fn toggle(
    e: On<PointerClick>,
    branches: Query<&Branch>,
    mut nodes: Query<&mut Node>,
    mut icons: Query<&mut Text>,
) -> Result {
    if e.button != PointerButton::Primary {
        return Ok(());
    }
    let branch = branches.get(e.entity)?;
    let mut node = nodes.get_mut(branch.body)?;
    let collapsed = node.display == Display::None;
    node.display = if collapsed {
        Display::Flex
    } else {
        Display::None
    };
    icons.get_mut(branch.arrow)?.0 = if collapsed { "−" } else { "+" }.into();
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
