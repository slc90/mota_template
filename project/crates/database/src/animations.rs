//! 角色行走、怪物动作和分层攻击特效。
use crate::atlases::{ATTACK_ATLAS, BAT_ATLAS, GREEN_SLIME_ATLAS};
use crate::{
    atlases::HERO_ATLAS,
    characters::{DEFAULT_STEP, Facing},
};
use bevy::math::IVec2;
use mota_animation::{Animation, Frame, Frames, Layer, Repeat, Source};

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

// 四个方向共用步长，Viewer 按数据库的每格耗时预览一整步。
pub(crate) struct WalkCycle {
    name: &'static str,
    pub(crate) frames: [Frame<usize>; 4],
}

impl WalkCycle {
    const fn new(name: &'static str, row: usize) -> Self {
        let first = row * HERO_ATLAS.layout.columns as usize;
        let duration = std::time::Duration::from_micros(DEFAULT_STEP.0.get() as u64 * 1000 / 4);
        let mut frames = [Frame {
            content: first,
            duration,
        }; 4];
        let mut i = 0;
        while i < frames.len() {
            frames[i].content += i;
            i += 1;
        }
        Self { name, frames }
    }

    const fn clip(&'static self) -> Animation {
        Animation {
            name: self.name,
            repeat: Repeat::Loop,
            frames: Frames::Atlas {
                atlas: HERO_ATLAS,
                sequence: &self.frames,
            },
        }
    }
}

pub(crate) struct HeroWalk {
    pub(crate) down: WalkCycle,
    left: WalkCycle,
    right: WalkCycle,
    up: WalkCycle,
}

impl HeroWalk {
    pub(crate) fn get(&self, facing: Facing) -> &WalkCycle {
        match facing {
            Facing::Down => &self.down,
            Facing::Left => &self.left,
            Facing::Right => &self.right,
            Facing::Up => &self.up,
        }
    }
}

pub(crate) static HERO_WALK: HeroWalk = HeroWalk {
    down: WalkCycle::new("勇士向下行走", 0),
    left: WalkCycle::new("勇士向左行走", 1),
    right: WalkCycle::new("勇士向右行走", 2),
    up: WalkCycle::new("勇士向上行走", 3),
};

/// 本塔的动画目录。
pub const ANIMATIONS: &[Animation] = &[
    SLIME_IDLE,
    BAT_ATTACK,
    FLASH_STRIKE,
    HERO_WALK.down.clip(),
    HERO_WALK.left.clip(),
    HERO_WALK.right.clip(),
    HERO_WALK.up.clip(),
];
