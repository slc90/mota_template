use crate::{
    FlowId, GameEvent,
    runtime::{Active, Invocation},
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use std::sync::atomic::{AtomicU8, Ordering};

/// 事件跨局保存的内容。引用运行时实体的消息在此转换为地图或对象的持久标识。
pub trait SaveEvent: GameEvent {
    /// 可独立于当前世界读写的消息数据。
    type Data: Serialize + DeserializeOwned;
    /// 采集消息内容。
    fn save(&self, world: &World) -> Result<Self::Data>;
    /// 用按地图编号排列的新楼层恢复引用。
    fn load(data: Self::Data, maps: &[Entity]) -> Result<Self>;
}

/// 按流程注册顺序保存的队列，每一项由对应消息类型负责读写。
#[derive(Clone, Serialize, Deserialize)]
pub struct EventSnapshot(Vec<Vec<u8>>);

#[derive(Serialize, Deserialize)]
struct Progress<T> {
    message: T,
    steps: Vec<u8>,
}

struct Queue {
    capture: fn(&mut World) -> Result<Vec<u8>>,
    restore: fn(&mut World, &[u8], &[Entity]) -> Result,
    clear: fn(&mut World),
}

#[derive(Resource, Default)]
struct Queues(Vec<Queue>);

pub(super) fn register<M: SaveEvent>(app: &mut App) {
    app.world_mut().init_resource::<Queues>();
    app.world_mut().resource_mut::<Queues>().0.push(Queue {
        capture: capture::<M>,
        restore: restore::<M>,
        clear: |world| {
            world.resource_mut::<Messages<M>>().clear();
            world.resource_mut::<Active<M>>().runs.clear();
        },
    });
}

fn capture<M: SaveEvent>(world: &mut World) -> Result<Vec<u8>> {
    world.resource_scope(|world, mut active: Mut<Active<M>>| {
        active.receive(world.resource::<Messages<M>>());
        let mut records = Vec::new();
        for run in &active.runs {
            records.push(Progress {
                message: run.message.save(world)?,
                steps: run
                    .state
                    .iter()
                    .map(|s| s.load(Ordering::Acquire))
                    .collect(),
            });
        }
        Ok(postcard::to_stdvec(&records)?)
    })
}

fn restore<M: SaveEvent>(world: &mut World, bytes: &[u8], maps: &[Entity]) -> Result {
    let records: Vec<Progress<M::Data>> = postcard::from_bytes(bytes)?;
    let mut active = world.resource_mut::<Active<M>>();
    for (index, record) in records.into_iter().enumerate() {
        if record.steps.len() != active.count {
            return Err("存档中的事件步骤与当前流程不一致".into());
        }
        active.runs.push(Invocation {
            message: M::load(record.message, maps)?,
            id: FlowId::restored::<M>(index),
            state: record.steps.into_iter().map(AtomicU8::new).collect(),
        });
    }
    Ok(())
}

impl EventSnapshot {
    /// 接收尚未入队的消息，保留每个并行分支的执行进度。
    pub fn capture(world: &mut World) -> Result<Self> {
        world.resource_scope(|world, queues: Mut<Queues>| {
            queues
                .0
                .iter()
                .map(|q| (q.capture)(world))
                .collect::<Result<Vec<_>>>()
                .map(Self)
        })
    }

    /// 直接恢复流程实例，无需再次发送消息。
    pub fn restore(self, world: &mut World, maps: &[Entity]) -> Result {
        world.resource_scope(|world, queues: Mut<Queues>| {
            if queues.0.len() != self.0.len() {
                return Err("存档中的事件与当前工程不一致".into());
            }
            for (q, bytes) in queues.0.iter().zip(self.0) {
                (q.restore)(world, &bytes, maps)?;
            }
            Ok(())
        })
    }
}

/// 一局结束时，丢弃旧局尚未处理的消息和流程。
pub fn clear_events(world: &mut World) {
    world.resource_scope(|world, queues: Mut<Queues>| {
        for q in &queues.0 {
            (q.clear)(world);
        }
    });
}
