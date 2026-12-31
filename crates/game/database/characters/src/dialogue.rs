use mota_image::{ImageInfo, characters::*};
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
}

// 一个选项只属于一个问题。菜单、剧情条件、对话手册和录像共用选项身份。
macro_rules! questions {
    ($($question:ident $label:literal { $($answer:ident => $text:literal),+ $(,)? })+) => {
        /// 发言时提出的问题。
        #[derive(Clone, Copy)]
        pub enum Question {
            $(#[doc = $label] $question,)+
        }

        /// 本塔的回答。同一句文字出现在不同问题时使用各自的变体。
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize,
            bevy::prelude::Event, bevy::prelude::Reflect)]
        pub enum Answer {
            $($(#[doc = $text] $answer,)+)+
        }

        impl Question {
            /// 返回问题的全部选项，按玩家看到的顺序排列。
            pub const fn answers(self) -> &'static [Answer] {
                match self {
                    $(Self::$question => &[$(Answer::$answer),+],)+
                }
            }
        }

        impl Answer {
            /// 选项、记录和事件查看共用的回答。
            pub const fn text(self) -> &'static str {
                match self {
                    $($(Self::$answer => $text,)+)+
                }
            }
        }
    };
}

questions! {
    SwordQuest "是否接受寻剑委托" {
        AcceptSwordQuest => "我会找回宝剑。",
        DeclineSwordQuest => "抱歉，我还有别的事。",
    }
    Departure "是否离开魔塔" {
        Stay => "继续探索",
        Leave => "离开魔塔",
    }
}
