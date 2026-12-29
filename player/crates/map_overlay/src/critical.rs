use crate::overlay::FONT_SIZE;
use bevy::prelude::Color;

/// 已经无伤时保留空行。
pub(super) fn label(critical: Option<u64>) -> (String, Color, f32) {
    (
        critical.map(|n| n.to_string()).unwrap_or_default(),
        Color::srgb_u8(0, 255, 255),
        FONT_SIZE,
    )
}
