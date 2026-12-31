use mota_group::Group;
use std::time::Duration;

/// 单句语音或短音效，文件路径相对 assets 目录。
#[derive(Clone, Copy)]
pub struct AudioClip {
    /// 文件路径或合成音效名。
    pub path: &'static str,
    pub(crate) synthesis: Option<Synthesis>,
}

#[derive(Clone, Copy)]
pub(crate) struct Synthesis {
    pub duration: Duration,
    pub generate: fn(Duration) -> Vec<u8>,
}

impl AudioClip {
    /// 使用磁盘上的录音。
    pub const fn file(path: &'static str) -> Self {
        Self {
            path,
            synthesis: None,
        }
    }

    /// 文件音频在素材目录内的相对路径。合成音效无需附带文件。
    pub fn file_path(self) -> Option<&'static str> {
        self.synthesis.is_none().then_some(self.path)
    }

    /// 由工程内的合成函数生成 WAV 音效。
    pub const fn synthesized(
        path: &'static str,
        duration: Duration,
        generate: fn(Duration) -> Vec<u8>,
    ) -> Self {
        Self {
            path,
            synthesis: Some(Synthesis { duration, generate }),
        }
    }
}

/// 音乐定义。
#[derive(Clone, Copy)]
pub struct MusicInfo {
    /// 工程内的曲名。
    pub name: &'static str,
    /// 相对于 assets 的音乐文件路径。
    pub path: &'static str,
}

/// 单次播放的音效或语音。
#[derive(Clone, Copy)]
pub struct SoundInfo {
    /// 音效名称或台词。
    pub name: &'static str,
    /// 音效或语音文件。
    pub audio: AudioClip,
}

/// 工程的音乐目录。
pub type MusicGroup = Group<MusicInfo>;
/// 工程的音效或语音目录。
pub type SoundGroup = Group<SoundInfo>;
