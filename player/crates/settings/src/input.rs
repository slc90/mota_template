use bevy::prelude::*;
use player_config::{PlayerConfig, SCALE_FACTORS, VOLUME_STEP};
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::{Screen, Setting, TitleChoice};

pub(super) const ITEMS: [Setting; 3] = [Setting::Music, Setting::Sound, Setting::Scale];

/// 注册设置页按键。无窗口模式下同样可以通过 BRP 操作。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| key.pressed),
    );
}

fn handle(
    key: Res<KeyChange>,
    mut screen: ResMut<Screen>,
    mut config: ResMut<PlayerConfig>,
) -> Result {
    let Screen::TitleSettings(selected) = key.screen else {
        return Ok(());
    };
    match key.key {
        KeyCode::Escape | KeyCode::KeyX => *screen = Screen::Title(TitleChoice::Settings),
        KeyCode::ArrowUp | KeyCode::ArrowDown => {
            let index = ITEMS
                .iter()
                .position(|&item| item == selected)
                .ok_or("找不到选中的游戏设置")?;
            let delta = if key.key == KeyCode::ArrowDown {
                1
            } else {
                ITEMS.len() - 1
            };
            *screen = Screen::TitleSettings(ITEMS[(index + delta) % ITEMS.len()]);
        }
        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
            let increase = key.key == KeyCode::ArrowRight;
            if adjust(&mut config, selected, increase) {
                config.save()?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn adjust(config: &mut PlayerConfig, selected: Setting, increase: bool) -> bool {
    let volume = match selected {
        Setting::Music => &mut config.music_volume,
        Setting::Sound => &mut config.sound_volume,
        Setting::Scale => {
            let current = config.scale_factor;
            let next = if increase {
                SCALE_FACTORS.into_iter().find(|&scale| scale > current)
            } else {
                SCALE_FACTORS.into_iter().rfind(|&scale| scale < current)
            };
            let Some(next) = next else { return false };
            config.scale_factor = next;
            return true;
        }
    };
    let next = if increase {
        (*volume + VOLUME_STEP).min(100)
    } else {
        volume.saturating_sub(VOLUME_STEP)
    };
    let changed = *volume != next;
    *volume = next;
    changed
}
