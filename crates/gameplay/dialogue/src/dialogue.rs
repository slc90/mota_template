use bevy::prelude::*;
use mota_event::{Action, Condition};
use mota_interaction::Sourced;
use std::collections::VecDeque;

/// 依次等待展示的对话，关闭当前对话时移除首条。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct DialogueQueue(pub VecDeque<String>);

/// 显示对话「指定目标」。
#[derive(Action)]
#[viewer("显示对话「{0}」")]
pub struct Say(pub &'static str);
impl<M: Sourced> Action<M> for Say {
    type Params = ResMut<'static, DialogueQueue>;
    fn execute(&self, _: &M, mut state: ResMut<DialogueQueue>) -> Result {
        state.0.push_back(self.0.to_owned());
        Ok(())
    }
}

/// 所有待显示的对话均已关闭。
pub struct DialogueClosed;
impl<M: Sourced> Condition<M> for DialogueClosed {
    fn check(&self, _: &M, w: &World) -> bool {
        w.resource::<DialogueQueue>().0.is_empty()
    }
}
