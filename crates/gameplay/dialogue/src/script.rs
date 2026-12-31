use mota_image::{ImageInfo, characters::*};
pub use mota_voices::Voice;
use serde::{Deserialize, Serialize};

/// 角色发言时的立绘位置。
#[derive(Clone, Copy)]
pub enum Side {
    /// 画面左侧。
    Left,
    /// 画面右侧。
    Right,
}

/// 角色在对话和手册中共用的外观。
pub struct Profile {
    /// 姓名。
    pub name: &'static str,
    /// 姓名颜色。
    pub ink: [u8; 3],
    /// 可选的立绘和位置。
    pub portrait: Option<(ImageInfo, Side)>,
}

/// 剧情中的说话人。
#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speaker {
    /// 塔门守卫。
    Guard,
    /// 接受委托的勇士。
    Hero,
    /// 封印中的声音。
    Echo,
}

impl Speaker {
    /// 每个角色独立指定姓名、颜色、立绘和显示位置。
    pub fn profile(self) -> Profile {
        match self {
            Self::Guard => Profile {
                name: "守卫",
                ink: [255, 202, 114],
                portrait: Some((GUARD_PORTRAIT, Side::Left)),
            },
            Self::Hero => Profile {
                name: "勇士",
                ink: [121, 211, 255],
                portrait: Some((HERO_PORTRAIT, Side::Right)),
            },
            Self::Echo => Profile {
                name: "神秘的声音",
                ink: [211, 172, 255],
                portrait: None,
            },
        }
    }

    /// 没有配音的台词。
    pub fn say(self, text: &'static str) -> Say {
        Say {
            speaker: Some(self),
            ..Say::narrate(text)
        }
    }

    /// 使用语音条目对应的台词。
    pub fn voiced(self, voice: Voice) -> Say {
        Say {
            voice: Some(voice),
            ..self.say(voice.clip().name)
        }
    }
}

/// 对话中可供选择的回答。
#[derive(
    Clone,
    Copy,
    Debug,
    PartialEq,
    Eq,
    Serialize,
    Deserialize,
    bevy::prelude::Event,
    bevy::prelude::Reflect,
)]
pub enum Answer {
    /// 接下寻剑委托。
    Accept,
    /// 拒绝寻剑委托。
    Decline,
    /// 离塔结束旅程。
    Leave,
    /// 留在塔中继续探索。
    Stay,
}

impl Answer {
    /// 选项、记录和事件查看共用的回答。
    pub fn text(self) -> &'static str {
        match self {
            Self::Accept => "我会找回宝剑。",
            Self::Decline => "抱歉，我还有别的事。",
            Self::Leave => "离开魔塔",
            Self::Stay => "继续探索",
        }
    }
}

/// 一个发言或旁白步骤。
pub struct Say {
    pub(super) speaker: Option<Speaker>,
    pub(super) text: &'static str,
    pub(super) voice: Option<Voice>,
    pub(super) answers: &'static [Answer],
}

impl Say {
    /// 不显示姓名和立绘的旁白。
    pub fn narrate(text: &'static str) -> Self {
        Self {
            speaker: None,
            text,
            voice: None,
            answers: &[],
        }
    }

    /// 将回答和问题放在同一页。
    pub fn ask(mut self, answers: &'static [Answer]) -> Self {
        self.answers = answers;
        self
    }
}
