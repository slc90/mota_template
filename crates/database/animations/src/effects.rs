use crate::{Animation, Frame, Frames, Layer, Repeat, Source};
use bevy::math::IVec2;
use mota_atlas::ATTACK_ATLAS;
const fn spark(index: usize, x: i32, y: i32) -> Layer {
    Layer {
        source: Source::Atlas(ATTACK_ATLAS.frame(index)),
        offset: IVec2::new(x, y),
    }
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
