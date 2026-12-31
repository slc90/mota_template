use crate::{GameEvent, SaveEvent};
use bevy::ecs::message::MessageCursor;
use bevy::{ecs::schedule::ScheduleLabel, prelude::*};
use std::{
    any::TypeId,
    sync::atomic::{AtomicU8, Ordering},
};

/// 每种消息的调度独立于 Update 和其他游戏流程。
#[derive(ScheduleLabel, Clone, Debug, Hash, PartialEq, Eq)]
pub struct EventSchedule(pub TypeId);

/// 推进一次游戏规则。回放跳转时可以在一次画面更新内重复运行。
#[derive(ScheduleLabel, Clone, Debug, Hash, PartialEq, Eq)]
pub struct GameTick;

/// 接收游戏消息，允许输入和移动在当帧将消息送入流程。
#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct ReceiveEvents;

/// 推进已接收的事件。暂停此集合时，消息接收器仍将新事件存入队列。
#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct AdvanceEvents;

/// 事件类型和本次消息编号共同标识流程实例。只在本局运行期间使用。
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlowId {
    kind: TypeId,
    name: &'static str,
    sequence: usize,
    restored: bool,
}

impl FlowId {
    /// 取得发出的消息对应的流程实例。
    pub fn of<M: GameEvent>(message: bevy::ecs::message::MessageId<M>) -> Self {
        Self {
            kind: TypeId::of::<M>(),
            name: M::TITLE.unwrap_or(std::any::type_name::<M>()),
            sequence: message.id,
            restored: false,
        }
    }
    pub(super) fn restored<M: GameEvent>(sequence: usize) -> Self {
        Self {
            kind: TypeId::of::<M>(),
            name: M::TITLE.unwrap_or(std::any::type_name::<M>()),
            sequence,
            restored: true,
        }
    }

    /// 判断实例是否属于指定事件类型。
    pub fn is<M: GameEvent>(&self) -> bool {
        self.kind == TypeId::of::<M>()
    }
}
impl std::fmt::Display for FlowId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}#{}{}",
            self.name,
            if self.restored { "存档" } else { "" },
            self.sequence
        )
    }
}

/// 一次流程的进度。并行步骤各自只写自己的完成标记。
#[derive(Resource)]
pub(crate) struct Invocation<M: GameEvent> {
    pub message: M,
    pub(super) id: FlowId,
    pub(super) state: Vec<AtomicU8>,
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
pub(super) struct Active<M: GameEvent> {
    pub(super) runs: Vec<Invocation<M>>,
    cursor: MessageCursor<M>,
    pub(super) count: usize,
}

impl<M: GameEvent> Active<M> {
    // 存档和正常接收共用同一个游标，暂停前最后发出的事件也只入队一次。
    pub(super) fn receive(&mut self, messages: &Messages<M>) {
        self.runs.extend(
            self.cursor
                .read_with_id(messages)
                .map(|(message, id)| Invocation {
                    message: message.clone(),
                    id: FlowId::of(id),
                    state: (0..self.count).map(|_| AtomicU8::new(PENDING)).collect(),
                }),
        );
    }
}

/// 等待指定类型的后续事件处理完毕，包括已发出、下次调度才会接收的消息。
pub fn settled<M: GameEvent>() -> Settled<M> {
    Settled::<M>(std::marker::PhantomData)
}

/// 指定事件类型的处理进度。
pub struct Settled<M>(std::marker::PhantomData<M>);
impl<M: GameEvent, N: GameEvent> crate::Condition<N> for Settled<M> {
    fn check(&self, _: &N, world: &World) -> bool {
        let active = world.resource::<Active<M>>();
        active.runs.is_empty() && active.cursor.is_empty(world.resource::<Messages<M>>())
    }
}

pub(crate) fn install<M: SaveEvent>(app: &mut App, count: usize) {
    crate::snapshot::register::<M>(app);
    app.add_message::<M>()
        .insert_resource(Active::<M> {
            runs: Vec::new(),
            cursor: default(),
            count,
        })
        .add_systems(
            GameTick,
            (
                (|incoming: Res<Messages<M>>, mut active: ResMut<Active<M>>| {
                    active.receive(&incoming);
                })
                .in_set(ReceiveEvents),
                advance::<M>.in_set(AdvanceEvents),
            )
                .chain(),
        );
}

// 等待只暂停对应的实例，其他实例仍可推进。具体的击败次序由战斗系统决定。
fn advance<M: GameEvent>(world: &mut World) {
    if world.resource::<Active<M>>().runs.is_empty() {
        return;
    }
    let active = std::mem::take(&mut world.resource_mut::<Active<M>>().runs);
    for invocation in active {
        world.insert_resource(invocation.id);
        world.insert_resource(invocation);
        world.run_schedule(EventSchedule(TypeId::of::<M>()));
        world.remove_resource::<FlowId>();
        if let Some(invocation) = world.remove_resource::<Invocation<M>>()
            && invocation
                .state
                .iter()
                .any(|s| s.load(Ordering::Acquire) == PENDING)
        {
            world.resource_mut::<Active<M>>().runs.push(invocation);
        }
    }
}
