use crate::overlay::FONT_SIZE;
use bevy::prelude::Color;
use mota_monsters::{MonsterInfo, special::Stat};

/// 伪装也隐藏是否存在临界。
pub(super) fn label(critical: Option<u64>, info: Option<&MonsterInfo>) -> (String, Color, f32) {
    let text = if info.is_some_and(|info| info.masks(Stat::Critical)) {
        "???".into()
    } else {
        critical.map(|n| n.to_string()).unwrap_or_default()
    };
    (text, Color::srgb_u8(0, 255, 255), FONT_SIZE)
}
