use bevy::prelude::*;
use mota_game_audio::{BackgroundMusic, Track};
use mota_maps::{Destination, Tower, roles::SealGuardian};
use mota_travel::MapFocused;

/// 本塔按区域和红龙的存活状态选曲。别馆沿用进入前的音乐。
pub(super) fn enter_map(
    entered: On<MapFocused>,
    floors: Query<&Destination>,
    guardians: Query<(), With<SealGuardian>>,
    music: Option<ResMut<BackgroundMusic>>,
) -> Result {
    let Some(mut music) = music else {
        return Ok(());
    };
    let track = match floors.get(entered.0)?.tower {
        Tower::Main if guardians.is_empty() => Track::Familiars,
        Tower::Main => Track::Tomorrow,
        Tower::Underground => Track::Gale,
        Tower::Annex => return Ok(()),
    };
    music.set_if_neq(BackgroundMusic::Playing(track));
    Ok(())
}
