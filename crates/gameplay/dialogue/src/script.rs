pub use mota_characters::dialogue::{Answer, Profile, Question, Side, Speaker};
pub use mota_voices::Voice;

/// 用本塔的说话人生成剧情发言。
pub trait Speak {
    /// 没有配音的台词。
    fn say(self, text: &'static str) -> Say;
    /// 使用语音条目对应的台词。
    fn voiced(self, voice: Voice) -> Say;
}

impl Speak for Speaker {
    fn say(self, text: &'static str) -> Say {
        Say {
            speaker: Some(self),
            ..Say::narrate(text)
        }
    }

    fn voiced(self, voice: Voice) -> Say {
        Say {
            voice: Some(voice),
            ..self.say(voice.clip().name)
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
    pub fn ask(mut self, question: Question) -> Self {
        self.answers = question.answers();
        self
    }
}
