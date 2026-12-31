use crate::{HazardSource, Hazards, HeroStats};
use bevy::prelude::*;
use mota_characters::{Joined, PARTY_MODE, PartyMode};
use mota_grid::{GridPosition, GridSize, MapSize};
use mota_object::Passage;

/// 从当前勇士能看见的来源预估整层地图，每格都从相同的生命值开始。
pub fn walking_damage(world: &World, hero: EntityRef, map: Entity) -> Vec<(GridPosition, u64)> {
    let (size, children) = world.entity(map).components::<(&MapSize, &Children)>();
    let objects = children.iter().map(|id| world.entity(id));
    let sources: Vec<_> = objects
        .clone()
        .filter_map(HazardSource::read)
        .filter(|source| source.known(hero))
        .collect();
    if sources.is_empty() {
        return Vec::new();
    }

    let mut blocked = std::collections::HashSet::new();
    for object in objects {
        let occupied = object.id() == hero.id()
            || (matches!(PARTY_MODE, PartyMode::Independent { blocking: true })
                && object.contains::<Joined>());
        if !occupied
            && !matches!(
                object.get::<Passage>(),
                Some(Passage::Blocked | Passage::OnBump)
            )
        {
            continue;
        }
        let (pos, area) = object.components::<(&GridPosition, &GridSize)>();
        for y in pos.y..pos.y + area.height {
            for x in pos.x..pos.x + area.width {
                blocked.insert((x, y));
            }
        }
    }

    let stats = HeroStats::read(hero);
    let mut result = Vec::new();
    for y in 0..size.height {
        for x in 0..size.width {
            if blocked.contains(&(x, y)) {
                continue;
            }
            let cell = GridPosition { x, y };
            if let Some(hazards) = Hazards::at(&cell, &sources) {
                let damage = hazards.damage(world, stats);
                if damage > 0 {
                    result.push((cell, damage));
                }
            }
        }
    }
    result
}
