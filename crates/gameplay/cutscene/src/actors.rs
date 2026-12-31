use crate::Stage;
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_characters::{Facing, Hero};
use mota_event::{Action, Condition, Describe, EventTarget, GameEvent, Target};
use mota_grid::GridPosition;
use std::marker::PhantomData;

/// 一段路线内的动作。走格和停留的时长以秒为单位。
#[derive(Clone, Copy)]
pub enum Cue {
    /// 朝指定方向走一格。
    Walk(Facing, f32),
    /// 停在当前格。
    Pause(f32),
    /// 原地转身。
    Turn(Facing),
}

/// 在开始过场后让一名角色按路线行动。对不同角色发出指令即可同时行动。
pub struct Direct<T> {
    target: Option<Target>,
    cues: &'static [Cue],
    marker: PhantomData<T>,
}
impl Direct<Hero> {
    /// 对本次玩家控制的勇士发出指令。
    pub fn hero(cues: &'static [Cue]) -> Self {
        Self {
            target: None,
            cues,
            marker: PhantomData,
        }
    }
}
impl<T: EventTarget> Direct<T> {
    /// 按地图标记选择唯一的剧情人物、勇士或怪物。
    pub fn actor(_: T, cues: &'static [Cue]) -> Self {
        Self {
            target: Some(Target::one::<T>()),
            cues,
            marker: PhantomData,
        }
    }
}

impl<T: Component> Describe for Direct<T> {
    fn describe(&self) -> String {
        let direction = |d: Facing| match d {
            Facing::Left => "左",
            Facing::Right => "右",
            Facing::Up => "上",
            Facing::Down => "下",
        };
        let steps = self
            .cues
            .iter()
            .map(|&cue| match cue {
                Cue::Walk(d, s) => format!("向{}走一格（{s} 秒）", direction(d)),
                Cue::Pause(s) => format!("停留 {s} 秒"),
                Cue::Turn(d) => format!("面朝{}", direction(d)),
            })
            .collect::<Vec<_>>()
            .join("，");
        format!("{}{}", self.target.map_or("勇士", Target::name), steps)
    }
}
impl<T: Component, M: GameEvent> Action<M> for Direct<T> {
    type Params = (
        ResMut<'static, Stage>,
        Single<'static, 'static, Entity, (With<T>, With<GridPosition>)>,
    );
    fn execute(&self, _: &M, (mut stage, actor): SystemParamItem<Self::Params>) -> Result {
        stage.actors.push(Route {
            actor: *actor,
            cues: self.cues,
            elapsed: 0.,
        });
        Ok(())
    }
    fn targets(&self) -> Vec<Target> {
        self.target.into_iter().collect()
    }
}

/// 等待一名指定角色完成自己的动作，其他人可以继续移动。
pub struct Arrived<T: Component>(pub T);
impl<T: Component, M: GameEvent> Condition<M> for Arrived<T> {
    fn check(&self, _: &M, w: &World) -> bool {
        !w.resource::<Stage>()
            .actors
            .iter()
            .any(|a| w.get::<T>(a.actor).is_some())
    }
}

pub(super) struct Route {
    actor: Entity,
    cues: &'static [Cue],
    elapsed: f32,
}

impl Stage {
    /// 获取地图对象在当前方格内的行走方向和进度。
    pub fn stride(&self, actor: Entity) -> Option<(Facing, f32)> {
        let route = self.actors.iter().find(|a| a.actor == actor)?;
        let Cue::Walk(d, s) = *route.cues.first()? else {
            return None;
        };
        Some((d, route.elapsed / s))
    }
}

/// 只执行路线指定的动作，不产生玩家移动、拾取或接触消息。
pub fn direct(
    mut stage: ResMut<Stage>,
    time: Res<Time>,
    mut actors: Query<(&mut GridPosition, Option<&mut Facing>)>,
    mut commands: Commands,
) -> Result {
    if stage.actors.is_empty() {
        return Ok(());
    }
    let delta = if stage.skipping {
        f32::INFINITY
    } else {
        time.delta_secs()
    };
    for route in &mut stage.actors {
        let (mut position, mut facing) = actors.get_mut(route.actor)?;
        route.elapsed += delta;
        while let Some((&cue, rest)) = route.cues.split_first() {
            if let Cue::Walk(d, _) | Cue::Turn(d) = cue {
                if let Some(f) = facing.as_deref_mut() {
                    *f = d
                } else {
                    commands.entity(route.actor).insert(d);
                }
            }
            let duration = match cue {
                Cue::Walk(_, s) | Cue::Pause(s) => s,
                Cue::Turn(_) => 0.,
            };
            if route.elapsed < duration {
                break;
            }
            if let Cue::Walk(d, _) = cue {
                let next = IVec2::new(position.x as i32, position.y as i32) + d.offset();
                position.x = next.x.try_into()?;
                position.y = next.y.try_into()?;
            }
            route.cues = rest;
            route.elapsed -= duration;
        }
    }
    stage.actors.retain(|a| !a.cues.is_empty());
    Ok(())
}
