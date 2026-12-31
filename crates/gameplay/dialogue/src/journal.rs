use crate::{Answer, Speaker, Voice};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 本局已发生的剧情。移动的撤回点和录像检查点共享未变化的记录。
#[derive(Default, Clone, Resource, Serialize, Deserialize, Reflect)]
#[reflect(opaque)]
#[reflect(Resource, Serialize, Deserialize)]
pub struct Journal {
    /// 按发生顺序保留每次交谈。
    pub talks: Arc<Vec<Conversation>>,
    /// 已经得到的线索。
    pub clues: Arc<Vec<Clue>>,
    /// 完成剧情后显示的结局名。
    pub ending: Option<String>,
}

/// 一次剧情流程中的对话记录。
#[derive(Clone, Serialize, Deserialize)]
pub struct Conversation {
    /// 制作者指定的标题。
    pub title: String,
    /// 对话发生时的楼层。
    pub floor: String,
    /// 按实际分支记录的台词与回答。
    pub lines: Vec<Line>,
}

/// 一句已经进入剧情的台词。
#[derive(Clone, Serialize, Deserialize)]
pub struct Line {
    /// 旁白没有说话人。
    pub speaker: Option<Speaker>,
    /// 发言内容。
    pub text: String,
    /// 可回听的语音。
    pub voice: Option<Voice>,
    /// 玩家当时确认的选项。
    pub answer: Option<Answer>,
}

/// 已获得的独立提示。
#[derive(Clone, Serialize, Deserialize)]
pub struct Clue {
    /// 线索标题。
    pub title: String,
    /// 线索正文。
    pub text: String,
    /// 提供这条线索的对话。
    pub source: String,
}
