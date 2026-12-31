use crate::{Animation, Frame, Frames, Layer, Repeat, Source};
use bevy::math::{IVec2, UVec2};
use mota_atlas::{ATTACK_ATLAS, SUPPORT_ATLAS};
use mota_image::terrains::SPIKES_UP;

const fn spark(index: usize, x: i32, y: i32) -> Layer {
    Layer::new(Source::Atlas(ATTACK_ATLAS.frame(index)), IVec2::new(x, y))
}

/// 光环下方先出现斩击，随后闪光向外扩散。
pub const FLASH_STRIKE: Animation = Animation {
    name: "闪光斩击",
    repeat: Repeat::Once,
    frames: Frames::Composite(&[
        Frame::new(&[spark(5, -12, -12)], 70),
        Frame::new(&[spark(6, -8, -8), spark(3, 0, 0)], 80),
        Frame::new(&[spark(7, 0, 0), spark(4, 0, 0)], 90),
        Frame::new(&[spark(8, 8, 8), spark(0, 0, 0)], 70),
        Frame::new(&[spark(1, 0, 0), spark(9, 0, 0)], 80),
        Frame::new(&[spark(2, 0, 0)], 60),
        Frame::new(&[spark(4, 0, 0)], 100),
    ]),
};

// 以勇士脚下为原点，漩涡随中心上移逐渐扩大。
const fn vortex(index: usize, x: i32, y: i32, side: u32, opacity: u8) -> Layer {
    Layer {
        source: Source::Atlas(SUPPORT_ATLAS.frame(index)),
        offset: IVec2::new(x, y - side as i32 / 2),
        size: Some(UVec2::splat(side)),
        opacity,
    }
}

/// 领域、夹击和阻击共用的六帧受伤特效。
pub const FIELD_HIT: Animation = Animation {
    name: "领域伤害",
    repeat: Repeat::Once,
    frames: Frames::Composite(&[
        Frame::new(&[vortex(0, 0, 10, 30, 100)], 50),
        Frame::new(&[vortex(0, 0, 18, 50, 130)], 50),
        Frame::new(&[vortex(0, 0, 28, 80, 150)], 50),
        Frame::new(
            &[vortex(0, 0, 36, 90, 180), vortex(1, 12, 20, 100, 255)],
            50,
        ),
        Frame::new(
            &[vortex(0, 0, 40, 100, 200), vortex(1, 12, 28, 100, 255)],
            50,
        ),
        Frame::new(&[vortex(0, 0, 44, 100, 140)], 50),
    ]),
};

const fn thrust(height: u32, opacity: u8) -> Layer {
    Layer {
        source: Source::Image(SPIKES_UP),
        offset: IVec2::ZERO,
        size: Some(UVec2::new(64, height)),
        opacity,
    }
}

/// 地刺从原格刺出，刺尖回落后露出常驻地形。
pub const SPIKE_HIT: Animation = Animation {
    name: "地刺突刺",
    repeat: Repeat::Once,
    frames: Frames::Composite(&[
        Frame::new(&[thrust(68, 180)], 25),
        Frame::new(&[thrust(88, 255)], 35),
        Frame::new(&[thrust(80, 220)], 40),
        Frame::new(&[thrust(68, 120)], 40),
    ]),
};
