use crate::catalog::Entry;
use bevy::prelude::*;
use viewer_widgets as ui;

#[derive(Resource, Default, PartialEq, Clone, Copy)]
pub(super) struct Selection {
    pub category: Option<Entity>,
    pub entry: Option<Entity>,
}

#[derive(Component)]
pub(super) struct CategoryRow {
    pub list: Entity,
    pub selected: Option<Entity>,
}

#[derive(Component)]
pub(super) struct EntryRow(pub Entry);

pub(super) fn choose_category(
    e: On<PointerClick>,
    categories: Query<&CategoryRow>,
    mut current: ResMut<Selection>,
) -> Result {
    if e.button == PointerButton::Primary {
        current.set_if_neq(Selection {
            category: Some(e.entity),
            entry: categories.get(e.entity)?.selected,
        });
    }
    Ok(())
}

pub(super) fn choose_entry(
    e: On<PointerClick>,
    mut categories: Query<&mut CategoryRow>,
    mut current: ResMut<Selection>,
) -> Result {
    if e.button == PointerButton::Primary
        && current.entry != Some(e.entity)
        && let Some(id) = current.category
    {
        categories.get_mut(id)?.selected = Some(e.entity);
        current.entry = Some(e.entity);
    }
    Ok(())
}

pub(super) fn highlight(
    current: Res<Selection>,
    categories: Query<(Entity, &CategoryRow)>,
    mut nodes: Query<&mut Node>,
    mut rows: Query<(&mut ui::Base, &mut BackgroundColor)>,
    mut previous: Local<Selection>,
) -> Result {
    if current.category != previous.category || previous.category.is_none() {
        for (id, category) in &categories {
            nodes.get_mut(category.list)?.display = if Some(id) == current.category {
                Display::Flex
            } else {
                Display::None
            };
        }
    }
    for id in [
        previous.category,
        previous.entry,
        current.category,
        current.entry,
    ]
    .into_iter()
    .flatten()
    {
        let (mut base, mut background) = rows.get_mut(id)?;
        let selected = Some(id) == current.category || Some(id) == current.entry;
        base.0 = if selected { ui::SELECTED } else { Color::NONE };
        background.0 = base.0;
    }
    *previous = *current;
    Ok(())
}
