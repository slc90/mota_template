use crate::overlay::FONT_SIZE;
use bevy::prelude::Color;
use mota_attributes::Health;
use mota_battle::Loss;
const INFINITY_SIZE: f32 = 34.;
pub(super) fn label(loss: Loss, hp: Health) -> (String, Color, f32) {
    let color = damage_color(&loss, hp);
    // 位数限制只影响显示，配色仍按实际损失计算。
    match loss {
        Loss::Infinite | Loss::Finite(1_000_000..) => {
            (Loss::Infinite.to_string(), color, INFINITY_SIZE)
        }
        loss => (loss.to_string(), color, FONT_SIZE),
    }
}

fn damage_color(loss: &Loss, health: Health) -> Color {
    const RED: Color = Color::srgb_u8(255, 0, 0);
    let Loss::Finite(value) = *loss else {
        return RED;
    };
    let hp = u64::from(health.0);
    // 先排除致命伤害，再用整数比较三等分的边界，避免大额损失乘三溢出。
    if value == 0 {
        Color::srgb_u8(0, 255, 0)
    } else if value >= hp {
        RED
    } else if value * 3 < hp {
        Color::WHITE
    } else if value * 3 < hp * 2 {
        Color::srgb_u8(255, 255, 0)
    } else {
        Color::srgb_u8(255, 127, 0)
    }
}
