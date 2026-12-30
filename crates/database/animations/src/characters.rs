use crate::{Animation, Frame, Frames, Repeat};
use mota_atlas::AtlasInfo;
// 四个方向共用步长，Viewer 按数据库的每格耗时预览一整步。
/// 单个方向的四帧行走动作。
pub struct WalkCycle {
    atlas: AtlasInfo,
    name: &'static str,
    /// 行走帧序列。
    pub frames: [Frame<usize>; 4],
}

impl WalkCycle {
    /// 当前角色的四向图集。
    pub const fn atlas(&self) -> AtlasInfo {
        self.atlas
    }
    const fn new(atlas: AtlasInfo, name: &'static str, row: usize, step_ms: u32) -> Self {
        let first = row * atlas.layout.columns as usize;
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
        Self {
            atlas,
            name,
            frames,
        }
    }

    /// 供数据库预览的动画。
    pub const fn clip(&'static self) -> Animation {
        Animation {
            name: self.name,
            repeat: Repeat::Loop,
            frames: Frames::Atlas {
                atlas: self.atlas,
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
pub const fn hero_walk(atlas: AtlasInfo, names: [&'static str; 4], step_ms: u32) -> HeroWalk {
    HeroWalk {
        down: WalkCycle::new(atlas, names[0], 0, step_ms),
        left: WalkCycle::new(atlas, names[1], 1, step_ms),
        right: WalkCycle::new(atlas, names[2], 2, step_ms),
        up: WalkCycle::new(atlas, names[3], 3, step_ms),
    }
}
