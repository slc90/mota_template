use bevy::prelude::*;
use mota_characters::{Facing, Hero};
use mota_map_render::{MapSprite, SpriteOffset};
use mota_movement::WalkStep;

pub(super) fn sync(
    hero: Query<(&Facing, &Children, Option<&WalkStep>), With<Hero>>,
    mut sprites: Query<(&mut Sprite, &mut SpriteOffset), With<MapSprite>>,
) {
    let Ok((&facing, children, step)) = hero.single() else {
        return;
    };
    let progress = step.map_or(0., WalkStep::progress);
    let delta = facing.offset().as_vec2() * progress;
    let frame = Hero::frame(facing, step.map_or(0, WalkStep::sequence_index));
    for child in children.iter() {
        let Ok((mut sprite, mut offset)) = sprites.get_mut(child) else {
            continue;
        };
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
