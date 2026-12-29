use crate::{Animation, Frame, Frames, Layer, Repeat, Source};
use bevy::math::IVec2;
use mota_atlas::{BAT_ATLAS, GREEN_SLIME_ATLAS};

/// 绿头怪往返播放，经过同一格的两次停留可以独立设置。
pub const SLIME_IDLE: Animation = Animation {
    name: "绿头怪待机",
    repeat: Repeat::Loop,
    frames: Frames::Atlas {
        atlas: GREEN_SLIME_ATLAS,
        sequence: &[
            Frame::new(0, 240),
            Frame::new(1, 120),
            Frame::new(2, 120),
            Frame::new(3, 240),
            Frame::new(2, 150),
            Frame::new(1, 150),
        ],
    },
};

const fn bat(frame: usize, x: i32, y: i32) -> Layer {
    Layer {
        source: Source::Atlas(BAT_ATLAS.frame(frame)),
        offset: IVec2::new(x, y),
    }
}

/// 只描述蝙蝠的俯冲轨迹，受击对象由战斗场景决定。
pub const BAT_ATTACK: Animation = Animation {
    name: "蝙蝠突袭",
    repeat: Repeat::Once,
    frames: Frames::Composite(&[
        Frame::new(&[bat(0, 56, 32)], 100),
        Frame::new(&[bat(1, 28, 16)], 80),
        Frame::new(&[bat(2, 0, 0)], 120),
        Frame::new(&[bat(3, -28, 12)], 80),
        Frame::new(&[bat(0, -56, 28)], 100),
    ]),
};
