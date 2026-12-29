use bevy::prelude::*;
use mota_details::{DetailRegistry, Details};
use mota_grid::GridPosition;
use mota_grid::GridSize;
use mota_object::EventLayer;
use mota_object::InteractiveLayer;
use mota_object::StaticLayer;

use mota_map_index::InstanceHandle;
use viewer_event_catalog::{EventCatalog, ShowEvent};

pub(super) struct Object {
    pub handle: Option<InstanceHandle>,
    pub links: Vec<(ShowEvent, &'static str)>,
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
        let handle = item.get::<InstanceHandle>().copied();
        let mut links = Vec::new();
        if let (Some(handle), Some(catalog)) = (handle, world.get_resource::<EventCatalog>()) {
            for &link in catalog.related(handle) {
                if let Some(entry) = catalog.get(link.event) {
                    links.push((link, entry.title));
                }
            }
        }
        groups[rank].push(Object {
            handle,
            links,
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
