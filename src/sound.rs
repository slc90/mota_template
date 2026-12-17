use crate::game::Game;
use bevy::{audio::Volume, prelude::*};

#[derive(Default)]
pub struct Mix {
    theme: String,
    player: Option<Entity>,
    last: u64,
}

pub fn play(mut commands: Commands, assets: Res<AssetServer>, g: Res<Game>, mut mix: Local<Mix>) {
    let current = if g.muted { "" } else { g.music() };
    if current != mix.theme {
        if let Some(player) = mix.player.take() {
            commands.entity(player).try_despawn();
        }
        if !current.is_empty() {
            let audio = assets.load(format!("audio/{current}.wav"));
            mix.player = Some(
                commands
                    .spawn((
                        AudioPlayer::new(audio),
                        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.38)),
                    ))
                    .id(),
            );
        }
        mix.theme = current.to_owned();
    }
    if mix.last != g.revision {
        mix.last = g.revision;
        if !g.muted && !g.cue.is_empty() {
            commands.spawn((
                AudioPlayer::new(assets.load(format!("audio/{}.wav", g.cue))),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.60)),
            ));
        }
    }
}
