use mota_audio::{SoundGroup, SoundInfo};
use mota_group::GroupEntry::Item;
use serde::{Deserialize, Serialize};

/// 保存和回听使用的语音条目。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Voice {
    /// 守卫委托寻找宝剑。
    Request,
    /// 勇士答应帮忙。
    Accept,
    /// 守卫告知祭坛的位置。
    Directions,
    /// 勇士告别。
    Depart,
}

impl Voice {
    /// 逐句取用同一份录音和台词。
    pub fn clip(self) -> SoundInfo {
        macro_rules! clip {
            ($name:literal, $path:literal) => {
                SoundInfo {
                    name: $name,
                    audio: mota_audio::embed_audio!(root = "../../../assets/voices", $path),
                }
            };
        }
        match self {
            Self::Request => clip!(
                "勇士，你能帮我找回遗失的宝剑吗？",
                "guard_request/01_guard.wav"
            ),
            Self::Accept => clip!("当然，交给我吧！", "guard_request/02_hero.wav"),
            Self::Directions => clip!(
                "谢谢你。宝剑就沉睡在一楼西侧的祭坛上。",
                "guard_request/03_guard.wav"
            ),
            Self::Depart => clip!("西边的祭坛，对吧？我这就去！", "guard_request/04_hero.wav"),
        }
    }
}

/// 按对话分组，按发言先后排列语音。
pub fn voices() -> SoundGroup {
    SoundGroup {
        name: "语音",
        entries: vec![
            SoundGroup {
                name: "守卫的委托",
                entries: [
                    Voice::Request,
                    Voice::Accept,
                    Voice::Directions,
                    Voice::Depart,
                ]
                .into_iter()
                .map(|voice| Item(voice.clip()))
                .collect(),
            }
            .into(),
        ],
    }
}
