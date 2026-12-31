use mota_group::Group;

/// 以调用方 crate 为基准嵌入指定根目录下的音频。
#[macro_export]
macro_rules! embed_audio {
    (root = $root:literal, $path:literal $(,)?) => {
        $crate::EmbeddedAudio {
            path: $path,
            bytes: include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/", $root, "/", $path)),
        }
    };
}

/// 可重复打开的音频文件。
#[derive(Clone, Copy)]
pub struct EmbeddedAudio {
    /// 所属类别根目录内的相对路径。
    pub path: &'static str,
    /// 编译时嵌入的文件内容。
    pub bytes: &'static [u8],
}

/// 音乐定义。
#[derive(Clone, Copy)]
pub struct MusicInfo {
    /// 工程内的曲名。
    pub name: &'static str,
    /// 音乐文件。
    pub audio: EmbeddedAudio,
}

/// 单次播放的音效或语音。
#[derive(Clone, Copy)]
pub struct SoundInfo {
    /// 音效名称或台词。
    pub name: &'static str,
    /// 音效或语音文件。
    pub audio: EmbeddedAudio,
}

/// 工程的音乐目录。
pub type MusicGroup = Group<MusicInfo>;
/// 工程的音效或语音目录。
pub type SoundGroup = Group<SoundInfo>;
