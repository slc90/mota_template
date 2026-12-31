use bevy::prelude::*;
use mota_characters::{CharacterDefinition, Facing, Hero, Joined, PARTY_MODE};
use mota_map_render::{MapSprite, SpriteOffset};
use mota_movement::WalkStep;

pub(super) fn sync(
    stage: Res<mota_cutscene::Stage>,
    characters: Query<(
        Entity,
        &CharacterDefinition,
        &Facing,
        &Children,
        Option<&WalkStep>,
        Has<Hero>,
        Has<Joined>,
    )>,
    objects: Query<(Entity, &Children, &Facing), Without<CharacterDefinition>>,
    mut sprites: Query<(&mut Sprite, &mut SpriteOffset), With<MapSprite>>,
) {
    if stage.is_changed() {
        for (id, children, facing) in &objects {
            let delta = stage
                .stride(id)
                .map_or(Vec2::ZERO, |(d, p)| d.offset().as_vec2() * p);
            for child in children.iter() {
                if let Ok((mut sprite, mut offset)) = sprites.get_mut(child) {
                    offset.set_if_neq(SpriteOffset(delta));
                    if sprite.flip_x != matches!(facing, Facing::Left) {
                        sprite.flip_x = matches!(facing, Facing::Left);
                    }
                }
            }
        }
    }
    for (id, definition, &facing, children, step, active, joined) in &characters {
        let alpha = if active {
            1.
        } else {
            PARTY_MODE.companion_alpha(joined)
        };
        let progress = stage
            .stride(id)
            .map_or_else(|| step.map_or(0., WalkStep::progress), |(_, p)| p);
        let delta = facing.offset().as_vec2() * progress;
        let frame = definition.frame(facing, definition.sequence_index(progress));
        for child in children.iter() {
            let Ok((mut sprite, mut offset)) = sprites.get_mut(child) else {
                continue;
            };
            if sprite.color.alpha() != alpha {
                sprite.color.set_alpha(alpha);
            }
            offset.set_if_neq(SpriteOffset(delta));
            if sprite
                .texture_atlas
                .as_ref()
                .is_some_and(|a| a.index != frame)
                && let Some(atlas) = &mut sprite.texture_atlas
            {
                atlas.index = frame;
            }
        }
    }
}
