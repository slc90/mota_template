use bevy::prelude::*;
use player_config::{PlayerConfig, SCALE_FACTORS, VOLUME_STEP};
use player_keyboard::{HandleInput, KeyChange};
use player_lifecycle::{GameMenuChoice, Screen, Setting, TitleChoice};

pub(super) const ITEMS: [Setting; 7] = [
    Setting::Music,
    Setting::Sound,
    Setting::Voice,
    Setting::Scale,
    Setting::MapDamage,
    Setting::AttackCritical,
    Setting::WalkDamage,
];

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
    let mut page = key.screen;
    let (selected, back) = match &mut page {
        Screen::TitleSettings(item) => (item, Screen::Title(TitleChoice::Settings)),
        Screen::GameSettings(item) => (item, Screen::GameMenu(Some(GameMenuChoice::Settings))),
        _ => return Ok(()),
    };
    match key.key {
        KeyCode::Escape | KeyCode::KeyX => *screen = back,
        KeyCode::ArrowUp | KeyCode::ArrowDown => {
            let index = ITEMS
                .iter()
                .position(|item| item == selected)
                .ok_or("找不到选中的游戏设置")?;
            let delta = if key.key == KeyCode::ArrowDown {
                1
            } else {
                ITEMS.len() - 1
            };
            *selected = ITEMS[(index + delta) % ITEMS.len()];
            *screen = page;
        }
        KeyCode::ArrowLeft | KeyCode::ArrowRight => {
            let increase = key.key == KeyCode::ArrowRight;
            if adjust(config.reborrow(), *selected, increase) {
                config.save()?;
            }
        }
        _ => {}
    }
    Ok(())
}

fn adjust(mut config: Mut<PlayerConfig>, selected: Setting, increase: bool) -> bool {
    let mut volume = match selected {
        Setting::Music => config.map_unchanged(|values| &mut values.music_volume),
        Setting::Sound => config.map_unchanged(|values| &mut values.sound_volume),
        Setting::Voice => config.map_unchanged(|values| &mut values.voice_volume),
        Setting::MapDamage => {
            return config
                .map_unchanged(|values| &mut values.show_map_damage)
                .set_if_neq(increase);
        }
        Setting::AttackCritical => {
            return config
                .map_unchanged(|values| &mut values.show_attack_critical)
                .set_if_neq(increase);
        }
        Setting::WalkDamage => {
            return config
                .map_unchanged(|values| &mut values.show_walk_damage)
                .set_if_neq(increase);
        }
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
    volume.set_if_neq(next)
}
