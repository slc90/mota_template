use bevy::prelude::*;
use mota_characters::{CharacterDefinition, Facing, Hero, Joined, PARTY_MODE};
use mota_map_render::{MapSprite, SpriteOffset};
use mota_movement::WalkStep;

pub(super) fn sync(
    characters: Query<
        (
            &Facing,
            &Children,
            Option<&WalkStep>,
            Has<Hero>,
            Has<Joined>,
        ),
        With<CharacterDefinition>,
    >,
    mut sprites: Query<(&mut Sprite, &mut SpriteOffset), With<MapSprite>>,
) {
    for (&facing, children, step, active, joined) in &characters {
        let alpha = if active {
            1.
        } else {
            PARTY_MODE.companion_alpha(joined)
        };
        let progress = step.map_or(0., WalkStep::progress);
        let delta = facing.offset().as_vec2() * progress;
        let frame = Hero::frame(facing, step.map_or(0, WalkStep::sequence_index));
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
