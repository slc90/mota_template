use crate::GameEvent;
use bevy::{ecs::schedule::ScheduleLabel, prelude::*};
use std::{
    any::TypeId,
    sync::atomic::{AtomicU8, Ordering},
};

/// 每种消息的调度独立于 Update 和其他游戏流程。
#[derive(ScheduleLabel, Clone, Debug, Hash, PartialEq, Eq)]
pub struct EventSchedule(pub TypeId);

/// 接收游戏消息，允许输入和移动在当帧将消息送入流程。
#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct ReceiveEvents;

/// 推进已接收的事件。暂停此集合时，消息接收器仍将新事件存入队列。
#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct AdvanceEvents;

/// 一次流程的进度。并行步骤各自只写自己的完成标记。
#[derive(Resource)]
pub(crate) struct Invocation<M: GameEvent> {
    pub message: M,
    state: Vec<AtomicU8>,
}

const PENDING: u8 = 0;
const DONE: u8 = 1;
const SKIPPED: u8 = 2;

impl<M: GameEvent> Invocation<M> {
    fn status(&self, id: usize) -> u8 {
        self.state[id].load(Ordering::Acquire)
    }
    pub fn ready(&self, id: usize, after: &[usize], guard: Option<usize>) -> bool {
        if self.status(id) != PENDING || after.iter().any(|&p| self.status(p) == PENDING) {
            return false;
        }
        if guard.is_some_and(|g| self.status(g) == SKIPPED) {
            self.finish(id, false);
            return false;
        }
        true
    }
    pub fn finish(&self, id: usize, passed: bool) {
        self.state[id].store(if passed { DONE } else { SKIPPED }, Ordering::Release);
    }
}

#[derive(Resource)]
struct Active<M: GameEvent>(Vec<Invocation<M>>);

pub(crate) fn install<M: GameEvent>(app: &mut App, count: usize) {
    app.add_message::<M>()
        .insert_resource(Active::<M>(Vec::new()))
        .add_systems(
            Update,
            (
                (move |mut incoming: MessageReader<M>, mut active: ResMut<Active<M>>| {
                    active
                        .0
                        .extend(incoming.read().cloned().map(|message| Invocation {
                            message,
                            state: (0..count).map(|_| AtomicU8::new(PENDING)).collect(),
                        }));
                })
                .in_set(ReceiveEvents),
                advance::<M>.in_set(AdvanceEvents),
            )
                .chain(),
        );
}

// 等待只暂停对应的实例，其他实例仍可推进。具体的击败次序由战斗系统决定。
fn advance<M: GameEvent>(world: &mut World) {
    if world.resource::<Active<M>>().0.is_empty() {
        return;
    }
    let active = std::mem::take(&mut world.resource_mut::<Active<M>>().0);
    for invocation in active {
        world.insert_resource(invocation);
        world.run_schedule(EventSchedule(TypeId::of::<M>()));
        if let Some(invocation) = world.remove_resource::<Invocation<M>>()
            && invocation
                .state
                .iter()
                .any(|s| s.load(Ordering::Acquire) == PENDING)
        {
            world.resource_mut::<Active<M>>().0.push(invocation);
        }
    }
}
