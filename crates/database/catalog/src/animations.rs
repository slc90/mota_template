use mota_animation::{Animation, BAT_ATTACK, FIELD_HIT, FLASH_STRIKE, SLIME_IDLE, SPIKE_HIT};
use mota_characters::{HERO_WALK, MAIDEN_WALK};

/// 本塔的动画目录。
pub const ANIMATIONS: &[Animation] = &[
    SLIME_IDLE,
    BAT_ATTACK,
    FLASH_STRIKE,
    FIELD_HIT,
    SPIKE_HIT,
    HERO_WALK.down.clip(),
    HERO_WALK.left.clip(),
    HERO_WALK.right.clip(),
    HERO_WALK.up.clip(),
    MAIDEN_WALK.down.clip(),
    MAIDEN_WALK.left.clip(),
    MAIDEN_WALK.right.clip(),
    MAIDEN_WALK.up.clip(),
];
