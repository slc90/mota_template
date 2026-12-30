use bevy::prelude::Reflect;
use mota_audio::MusicInfo;
use serde::{Deserialize, Serialize};

/// 本塔可以选用的曲目。存档只记录曲目，独立于 Viewer 的分组和排列顺序。
#[derive(Clone, Copy, PartialEq, Eq, Reflect, Serialize, Deserialize)]
pub enum Track {
    /// 明日へ向かって。
    Tomorrow,
    /// 疾风。
    Gale,
    /// 使い魔たちの調べ。
    Familiars,
    /// 深海少女。
    DeepSea,
}

impl Track {
    /// 与素材目录共用的曲名和音频文件。
    pub fn info(self) -> MusicInfo {
        match self {
            Self::Tomorrow => crate::TOMORROW,
            Self::Gale => crate::GALE,
            Self::Familiars => crate::FAMILIARS,
            Self::DeepSea => crate::DEEP_SEA,
        }
    }
}
