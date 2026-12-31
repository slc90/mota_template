use crate::Clip;
use bevy::prelude::*;
use mota_dialogue::DialogueQueue;
use mota_event::{Action, Condition, Describe, GameEvent};
use mota_game_audio::PlaySound;

/// 由事件流程切换镜头，跳过时继续执行流程里的剧情动作。
#[derive(Default, Resource, Reflect)]
#[reflect(Resource)]
pub struct Stage {
    #[reflect(ignore)]
    pub(super) actors: Vec<crate::actors::Route>,
    /// 当前过场临时取景的位置。
    #[reflect(ignore)]
    pub focus: Option<crate::Focus>,
    #[reflect(ignore)]
    clip: Option<&'static Clip>,
    /// 当前镜头已经播放的秒数。
    pub elapsed: f32,
    /// 跳过状态持续到下一个问题或这段演出的终点。
    pub skipping: bool,
}

impl Stage {
    /// 保留同一次过场的跳过请求。
    pub fn play(&mut self, clip: &'static Clip) {
        self.focus = None;
        self.clip = Some(clip);
        self.elapsed = 0.;
    }
    /// 当前显示的镜头。
    pub fn clip(&self) -> Option<&'static Clip> {
        self.clip
    }
    /// 等待完成或已请求跳过。
    pub fn done(&self) -> bool {
        self.skipping || self.clip.is_none_or(|c| self.elapsed >= c.duration)
    }
    /// 跳过台词但保留手册中的记录。在选项处恢复正常阅读。
    pub fn skip(&mut self, dialogue: Option<&mut DialogueQueue>) {
        if self.clip.is_none() {
            return;
        }
        self.skipping = true;
        if let Some(queue) = dialogue {
            queue.skip();
            if !queue.pending.is_empty() {
                self.skipping = false;
            }
        }
    }
}

/// 正常游玩和录像按同一游戏时间推进，停在末帧时不重复触发音效。
pub fn advance(mut stage: ResMut<Stage>, time: Res<Time>, mut commands: Commands) {
    let Some(clip) = stage.clip else { return };
    if stage.done() {
        return;
    }
    let before = stage.elapsed;
    stage.elapsed = (before + time.delta_secs()).min(clip.duration);
    for &(at, sound) in clip.sounds {
        if before <= at && (at < stage.elapsed || (at == clip.duration && stage.done())) {
            commands.trigger(PlaySound(sound));
        }
    }
}

/// 开始一幕或切换到下一幕。
pub struct Play(pub &'static Clip);
impl Describe for Play {
    fn describe(&self) -> String {
        format!("播放「{}」", self.0.name)
    }
}
impl<M: GameEvent> Action<M> for Play {
    type Params = ResMut<'static, Stage>;
    fn execute(&self, _: &M, mut stage: ResMut<Stage>) -> Result {
        stage.play(self.0);
        Ok(())
    }
}

/// 等待当前镜头播完。
pub struct Finished;
impl<M: GameEvent> Condition<M> for Finished {
    fn check(&self, _: &M, w: &World) -> bool {
        let stage = w.resource::<Stage>();
        stage.done() && stage.actors.is_empty()
    }
}

/// 清除画面和跳过请求。
#[derive(Action)]
#[viewer("结束过场演出")]
pub struct Finish;
impl<M: GameEvent> Action<M> for Finish {
    type Params = ResMut<'static, Stage>;
    fn execute(&self, _: &M, mut stage: ResMut<Stage>) -> Result {
        *stage = Stage::default();
        Ok(())
    }
}
