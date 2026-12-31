use mota_audio::{SoundGroup, SoundInfo};
use mota_group::GroupEntry::Item;

macro_rules! embed_sounds {
    ($path:literal) => {
        mota_audio::embed_audio!(root = "../../../assets/sounds", $path)
    };
}

/// 系统音。
pub const SYSTEM: SoundInfo = SoundInfo {
    name: "系统音",
    audio: embed_sounds!("004-System04.ogg"),
};

/// 动作音。
pub const ACTION: SoundInfo = SoundInfo {
    name: "动作音",
    audio: embed_sounds!("086-Action01.ogg"),
};

/// 祭坛宝剑与开场剑鞘共用的轻鸣。
pub const BLADE: SoundInfo = SoundInfo {
    name: "剑鸣",
    audio: mota_audio::EmbeddedAudio {
        path: "blade.wav",
        bytes: include_bytes!(concat!(env!("OUT_DIR"), "/blade.wav")),
    },
};

/// 塔顶铜钟的一次撞击声。
pub const BELL: SoundInfo = SoundInfo {
    name: "晨钟",
    audio: mota_audio::EmbeddedAudio {
        path: "bell.wav",
        bytes: include_bytes!(concat!(env!("OUT_DIR"), "/bell.wav")),
    },
};

/// 按浏览顺序列出音效。
pub fn sounds() -> SoundGroup {
    SoundGroup {
        name: "音效",
        entries: vec![
            SoundGroup {
                name: "系统",
                entries: vec![Item(SYSTEM)],
            }
            .into(),
            SoundGroup {
                name: "动作",
                entries: vec![Item(ACTION), Item(BLADE), Item(BELL)],
            }
            .into(),
        ],
    }
}
