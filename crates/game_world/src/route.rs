use crate::{Replay, Step, checkpoint::Checkpoint};
use bevy::prelude::*;
use mota_characters::Hero;
use mota_grid::GridPosition;
use mota_map_index::InstanceHandle;

/// 正在回放的路线。第 0 步是录像起点，每完成一次操作缓存一份局内快照。
#[derive(Resource)]
pub struct Route {
    steps: Vec<Step>,
    completed: usize,
    checkpoints: Vec<Checkpoint>,
}

impl Route {
    /// 用独立录像创建本局并保留起点。
    pub fn open(world: &mut World, replay: Replay) -> Result {
        replay.start.restore(world)?;
        let start = capture(world)?;
        world.insert_resource(Self {
            steps: replay.steps,
            completed: 0,
            checkpoints: vec![start],
        });
        Ok(())
    }

    /// 已播放完的操作数。
    pub fn completed(&self) -> usize {
        self.completed
    }

    /// 录像中的操作总数。
    pub fn total(&self) -> usize {
        self.steps.len()
    }

    /// 尚未完成的第一步，到达末尾时为空。
    pub fn next_step(&self) -> Option<Step> {
        self.steps.get(self.completed).copied()
    }

    /// 在操作和后续事件完成后前进一步。重播经过旧位置时沿用已有快照。
    pub fn complete(world: &mut World) -> Result {
        world.resource_scope(|world, mut route: Mut<Self>| -> Result {
            route.completed += 1;
            if route.completed == route.checkpoints.len() {
                route.checkpoints.push(capture(world)?);
            }
            Ok(())
        })
    }

    /// 恢复到目标步或之前最近的缓存位置，返回实际到达的步数。
    pub fn restore(world: &mut World, target: usize) -> Result<usize> {
        world.resource_scope(|world, mut route: Mut<Self>| -> Result<usize> {
            let index = target.min(route.checkpoints.len() - 1);
            route.checkpoints[index].restore(world)?;
            route.completed = index;
            Ok(index)
        })
    }
}

fn capture(world: &mut World) -> Result<Checkpoint> {
    let (hero, &id, pos) = world
        .query_filtered::<(Entity, &InstanceHandle, &GridPosition), With<Hero>>()
        .single(world)?;
    Checkpoint::capture(world, hero, id, pos.clone())
}
