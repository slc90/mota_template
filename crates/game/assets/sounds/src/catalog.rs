use mota_audio::{AudioClip, SoundGroup, SoundInfo};
use mota_group::GroupEntry::Item;
use std::time::Duration;

/// 系统音。
pub const SYSTEM: SoundInfo = SoundInfo {
    name: "系统音",
    audio: AudioClip::file("sounds/004-System04.ogg"),
};

/// 动作音。
pub const ACTION: SoundInfo = SoundInfo {
    name: "动作音",
    audio: AudioClip::file("sounds/086-Action01.ogg"),
};

/// 祭坛宝剑与开场剑鞘共用的轻鸣。
pub const BLADE: SoundInfo = SoundInfo {
    name: "剑鸣",
    audio: AudioClip::synthesized(
        "blade.wav",
        Duration::from_millis(1600),
        crate::synthesis::blade,
    ),
};

/// 塔顶铜钟的一次撞击声。
pub const BELL: SoundInfo = SoundInfo {
    name: "晨钟",
    audio: AudioClip::synthesized(
        "bell.wav",
        Duration::from_millis(4600),
        crate::synthesis::bell,
    ),
};

/// 频繁触发的短音效及需要现场合成的音效，供 Player 常驻。
pub const PRELOADED: &[SoundInfo] = &[SYSTEM, ACTION, BLADE, BELL];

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
