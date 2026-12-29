use crate::{Animation, Frame, Frames, Repeat};
use mota_atlas::HERO_ATLAS;
// 四个方向共用步长，Viewer 按数据库的每格耗时预览一整步。
/// 单个方向的四帧行走动作。
pub struct WalkCycle {
    name: &'static str,
    /// 行走帧序列。
    pub frames: [Frame<usize>; 4],
}

impl WalkCycle {
    const fn new(name: &'static str, row: usize, step_ms: u32) -> Self {
        let first = row * HERO_ATLAS.layout.columns as usize;
        let duration = std::time::Duration::from_micros(step_ms as u64 * 1000 / 4);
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

    /// 供数据库预览的动画。
    pub const fn clip(&'static self) -> Animation {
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

/// 勇士四个方向的行走动作。
pub struct HeroWalk {
    /// 向下。
    pub down: WalkCycle,
    /// 向左。
    pub left: WalkCycle,
    /// 向右。
    pub right: WalkCycle,
    /// 向上。
    pub up: WalkCycle,
}

/// 根据角色每格耗时生成四向行走动画。
pub const fn hero_walk(step_ms: u32) -> HeroWalk {
    HeroWalk {
        down: WalkCycle::new("勇士向下行走", 0, step_ms),
        left: WalkCycle::new("勇士向左行走", 1, step_ms),
        right: WalkCycle::new("勇士向右行走", 2, step_ms),
        up: WalkCycle::new("勇士向上行走", 3, step_ms),
    }
}
