use mota_animation::{Animation, BAT_ATTACK, FIELD_HIT, FLASH_STRIKE, SLIME_IDLE, SPIKE_HIT};

/// 独立于角色行走的动画目录。
pub const ANIMATIONS: &[Animation] = &[SLIME_IDLE, BAT_ATTACK, FLASH_STRIKE, FIELD_HIT, SPIKE_HIT];
