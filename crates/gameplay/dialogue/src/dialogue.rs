use crate::{Answer, Clue, Conversation, Journal, Line, Say};
use bevy::prelude::*;
use mota_event::{Action, Condition, Describe, FlowId};
use mota_interaction::Sourced;
use mota_map_index::{CurrentMap, MapId, MapIndex};
use std::{collections::VecDeque, sync::Arc};

/// 一句待显示台词在手册中的位置和可选回答。
#[derive(Reflect)]
pub struct Prompt {
    talk: usize,
    line: usize,
    /// 由上至下的回答。
    pub answers: Vec<Answer>,
    /// 当前高亮的回答。
    pub selected: usize,
}

impl Prompt {
    /// 使用手册中的原始台词。
    pub fn line<'a>(&self, book: &'a Journal) -> &'a Line {
        &book.talks[self.talk].lines[self.line]
    }
    /// 本次发言的位置，用于区分连续出现的同一句台词。
    pub fn position(&self) -> (usize, usize) {
        (self.talk, self.line)
    }
}

/// 剧情执行期间的阅读位置。不将运行中的流程句柄写入手册。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct DialogueQueue {
    /// 当前台词在队首。
    pub pending: VecDeque<Prompt>,
    #[reflect(ignore)]
    active: Vec<(FlowId, usize)>,
}

impl DialogueQueue {
    fn talk_for(&self, run: FlowId) -> Option<usize> {
        self.active
            .iter()
            .find(|(id, _)| *id == run)
            .map(|&(_, talk)| talk)
    }

    /// 完成一次流程。再次触发同一段对话时创建新记录。
    pub fn finish(&mut self, id: FlowId) {
        self.active.retain(|(run, _)| *run != id);
    }

    /// 只跳过连续发言，在第一个问题前停下。
    pub fn skip(&mut self) {
        while self.pending.front().is_some_and(|p| p.answers.is_empty()) {
            self.pending.pop_front();
        }
    }

    /// 确认当前台词，按实际选择记录回答。
    pub fn advance(&mut self, book: &mut Journal) -> Option<Answer> {
        let prompt = self.pending.pop_front()?;
        let answer = *prompt.answers.get(prompt.selected)?;
        Arc::make_mut(&mut book.talks)[prompt.talk].lines[prompt.line].answer = Some(answer);
        Some(answer)
    }
}

impl Describe for Say {
    fn describe(&self) -> String {
        let who = self.speaker.map_or("旁白", |s| s.profile().name);
        let mut label = format!("{who}「{}」", self.text);
        for answer in self.answers {
            label.push_str(&format!("\n・{}", answer.text()));
        }
        label
    }
}

impl<M: Sourced> Action<M> for Say {
    fn voice(&self) -> Option<mota_audio::AudioClip> {
        self.voice.map(|v| v.clip().audio)
    }

    type Params = (
        ResMut<'static, DialogueQueue>,
        ResMut<'static, Journal>,
        Res<'static, FlowId>,
        Res<'static, MapIndex>,
        Res<'static, CurrentMap>,
        Query<'static, 'static, &'static MapId>,
    );
    fn execute(
        &self,
        _: &M,
        (mut queue, mut book, run, index, current, maps): bevy::ecs::system::SystemParamItem<
            Self::Params,
        >,
    ) -> Result {
        let talks = Arc::make_mut(&mut book.talks);
        let talk = if let Some(id) = queue.talk_for(*run) {
            id
        } else {
            let id = talks.len();
            let floor = index
                .map(*maps.get(current.0)?)
                .ok_or("找不到对话楼层")?
                .0
                .name;
            talks.push(Conversation {
                title: M::TITLE.unwrap_or("对话").into(),
                floor: floor.into(),
                lines: vec![],
            });
            queue.active.push((*run, id));
            id
        };
        let lines = &mut talks[talk].lines;
        queue.pending.push_back(Prompt {
            talk,
            line: lines.len(),
            answers: self.answers.to_vec(),
            selected: 0,
        });
        lines.push(Line {
            speaker: self.speaker,
            text: self.text.into(),
            voice: self.voice,
            answer: None,
        });
        Ok(())
    }
}

/// 所有待显示的对话均已关闭。
pub struct DialogueClosed;
impl<M: Sourced> Condition<M> for DialogueClosed {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<DialogueQueue>().pending.is_empty()
    }
}

/// 当前剧情流程中刚刚确认的回答。同一个问题再次出现时，只采用本次的选择。
pub struct Answered(pub Answer);
impl<M: Sourced> Condition<M> for Answered {
    fn check(&self, _: &M, w: &World) -> bool {
        let queue = w.resource::<DialogueQueue>();
        let book = w.resource::<Journal>();
        queue.talk_for(*w.resource::<FlowId>()).and_then(|talk| {
            book.talks[talk]
                .lines
                .iter()
                .rev()
                .find_map(|line| line.answer)
        }) == Some(self.0)
    }
}

impl Journal {
    fn answers(&self) -> impl Iterator<Item = Answer> + '_ {
        self.talks
            .iter()
            .rev()
            .flat_map(|talk| talk.lines.iter().filter_map(|line| line.answer))
    }
}

/// 玩家在本局选过的回答。
pub struct Chose(pub Answer);
impl<M: Sourced> Condition<M> for Chose {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Journal>()
            .answers()
            .any(|answer| answer == self.0)
    }
}

/// 本局已经回答过指定问题，新增选项时无需修改条件。
pub struct HasAnswered(pub crate::Question);
impl<M: Sourced> Condition<M> for HasAnswered {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<Journal>()
            .answers()
            .any(|answer| self.0.answers().contains(&answer))
    }
}

/// 在流程指定的位置将线索写入本局手册。
#[derive(Action)]
#[viewer("获得线索「{0}」：{1}")]
pub struct Reveal(pub &'static str, pub &'static str);
impl<M: Sourced> Action<M> for Reveal {
    type Params = ResMut<'static, Journal>;
    fn execute(&self, _: &M, mut book: ResMut<Journal>) -> Result {
        Arc::make_mut(&mut book.clues).push(Clue {
            title: self.0.into(),
            text: self.1.into(),
            source: M::TITLE.unwrap_or("对话").into(),
        });
        Ok(())
    }
}

/// 在结局内容读完后结束本局。
#[derive(Action)]
#[viewer("达成结局「{0}」")]
pub struct Conclude(pub &'static str);
impl<M: Sourced> Action<M> for Conclude {
    type Params = ResMut<'static, Journal>;
    fn execute(&self, _: &M, mut book: ResMut<Journal>) -> Result {
        book.ending = Some(self.0.into());
        Ok(())
    }
}
