use bevy::prelude::*;
use mota_details::{DetailRegistry, Details};
use mota_map::{EventLayer, GridPosition, GridSize, InteractiveLayer, StaticLayer};

pub(super) struct Object {
    pub entity: Entity,
    pub name: String,
    pub fields: Details,
}

pub(super) fn at(world: &World, root: Entity, cell: &GridPosition) -> Vec<Object> {
    let mut groups: [Vec<Object>; 4] = default();
    let Some(children) = world.get::<Children>(root) else {
        return Vec::new();
    };
    let registry = world.resource::<DetailRegistry>();
    for id in children.iter() {
        let item = world.entity(id);
        let (Some(position), Some(size)) = (item.get::<GridPosition>(), item.get::<GridSize>())
        else {
            continue;
        };
        if !size.contains(position, cell) {
            continue;
        }
        let rank = [
            item.contains::<InteractiveLayer>(),
            item.contains::<EventLayer>(),
            item.contains::<StaticLayer>(),
        ]
        .into_iter()
        .position(|present| present)
        .unwrap_or(3);
        groups[rank].push(Object {
            entity: id,
            name: item
                .get::<Name>()
                .map_or("未命名对象", Name::as_str)
                .to_owned(),
            fields: registry.read(item),
        });
    }
    groups.into_iter().flatten().collect()
}
