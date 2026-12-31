use crate::{Clip, Stage, progress};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_animation::Animation;
use mota_event::{Action, Condition, Describe, EventTarget, GameEvent, Target};
use mota_grid::GridPosition;

/// 临时镜头，楼层和落点来自地图对象。对象消失后仍可看到原处。
#[derive(Clone, Copy)]
pub struct Focus {
    /// 画面所在地图。
    pub map: Entity,
    /// 镜头起始时选中的对象位置或指定方格。
    pub cell: Vec2,
    /// 镜头需要跟随的对象。
    pub actor: Option<Entity>,
    /// 相对目标的起始偏移，以格为单位。
    pub offset: Vec2,
    /// 平移时间。
    pub duration: f32,
    /// 目标上的一次特效。
    pub effect: Option<Animation>,
}

impl Focus {
    /// 目标移动时直接使用它的当前位置。
    pub fn center(self, time: f32, subject: Option<Vec2>) -> Vec2 {
        subject.unwrap_or(self.cell) + self.offset * (1. - progress(time, 0., self.duration))
    }
}

/// 让镜头对准指定地图角色或它所在楼层的指定方格。
pub struct Shot<T> {
    target: T,
    clip: &'static Clip,
    cell: Option<UVec2>,
    offset: Vec2,
    duration: f32,
    effect: Option<Animation>,
}

impl<T: EventTarget> Shot<T> {
    /// 镜头跟随目标所在方格。
    pub fn on(target: T, clip: &'static Clip) -> Self {
        Self {
            target,
            clip,
            cell: None,
            offset: Vec2::ZERO,
            duration: 0.,
            effect: None,
        }
    }
    /// 改为显示该地图上的固定方格。
    pub fn at(mut self, cell: UVec2) -> Self {
        self.cell = Some(cell);
        self
    }
    /// 从目标周围的指定偏移平移到目标。
    pub fn pan(mut self, offset: Vec2, seconds: f32) -> Self {
        self.offset = offset;
        self.duration = seconds;
        self
    }
    /// 镜头开始时在目标处播放动画。
    pub fn with_effect(mut self, clip: Animation) -> Self {
        self.effect = Some(clip);
        self
    }
}
impl<T: EventTarget> Describe for Shot<T> {
    fn describe(&self) -> String {
        let mut text = if let Some(cell) = self.cell {
            format!(
                "镜头切到{}所在楼层的（{}，{}）",
                self.target, cell.x, cell.y
            )
        } else {
            format!("镜头对准{}", self.target)
        };
        if self.duration > 0. {
            text.push_str(&format!("，用 {} 秒移到目标", self.duration))
        }
        if let Some(effect) = self.effect {
            text.push_str(&format!("，播放「{}」", effect.name))
        }
        text
    }
}
impl<T: EventTarget, M: GameEvent> Action<M> for Shot<T> {
    type Params = (
        ResMut<'static, Stage>,
        Single<'static, 'static, (Entity, &'static ChildOf, &'static GridPosition), With<T>>,
    );
    fn execute(&self, _: &M, (mut stage, target): SystemParamItem<Self::Params>) -> Result {
        let (id, parent, pos) = *target;
        stage.play(self.clip);
        stage.focus = Some(Focus {
            map: parent.parent(),
            cell: self.cell.unwrap_or(UVec2::new(pos.x, pos.y)).as_vec2(),
            actor: self.cell.is_none().then_some(id),
            offset: self.offset,
            duration: self.duration,
            effect: self.effect,
        });
        Ok(())
    }
    fn targets(&self) -> Vec<Target> {
        vec![Target::one::<T>()]
    }
}

/// 等到镜头中的指定时刻再执行剧情动作。
pub struct Elapsed(pub f32);
impl<M: GameEvent> Condition<M> for Elapsed {
    fn check(&self, _: &M, w: &World) -> bool {
        let stage = w.resource::<Stage>();
        stage.skipping || stage.elapsed >= self.0
    }
}
