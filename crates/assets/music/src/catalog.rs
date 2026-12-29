use mota_audio::{MusicGroup, MusicInfo};
use mota_group::GroupEntry::Item;

macro_rules! embed_music {
    ($path:literal) => {
        mota_audio::embed_audio!(root = "../../../assets/music", $path)
    };
}

/// 明日へ向かって。
pub const TOMORROW: MusicInfo = MusicInfo {
    name: "明日へ向かって",
    audio: embed_music!("BGM/光宗信吉 - 明日へ向かって.mp3"),
};

/// 疾风。
pub const GALE: MusicInfo = MusicInfo {
    name: "疾风",
    audio: embed_music!("BGM/光宗信吉 - 疾風.mp3"),
};

/// 使い魔たちの調べ。
pub const FAMILIARS: MusicInfo = MusicInfo {
    name: "使い魔たちの調べ",
    audio: embed_music!("Songs/能登麻美子 - 使い魔たちの調べ.mp3"),
};

/// 深海少女。
pub const DEEP_SEA: MusicInfo = MusicInfo {
    name: "深海少女",
    audio: embed_music!("Songs/十九遥 - 深海少女.mp3"),
};

/// 按浏览顺序列出音乐。
pub fn music() -> MusicGroup {
    MusicGroup {
        name: "音乐",
        entries: vec![
            MusicGroup {
                name: "纯音乐",
                entries: vec![Item(TOMORROW), Item(GALE)],
            }
            .into(),
            MusicGroup {
                name: "歌曲",
                entries: vec![Item(FAMILIARS), Item(DEEP_SEA)],
            }
            .into(),
        ],
    }
}
