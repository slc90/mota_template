use crate::Snapshot;
use bevy::prelude::*;
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_interaction::{InteractionOutcome, StepInteractions, StepTarget};
use mota_map_index::InstanceHandle;

// 本塔按交互种类设置撤回范围，所有道具共用拾取开关。
const BATTLE: bool = true;
const PICKUP: bool = true;
const UNLOCK: bool = true;
const PURCHASE: bool = true;

/// 记录勇士直接触发的交互，后续机关和剧情不单独记录。
pub struct UndoPlugin;

impl Plugin for UndoPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(prepare)
            .add_observer(record)
            .add_systems(PostUpdate, discard_unused);
    }
}

/// 本局可逐次撤回的交互记录，独立于手动存档。
#[derive(Resource, Default)]
pub struct UndoHistory(Vec<Snapshot>);

impl UndoHistory {
    /// 玩家当前是否有可撤回的交互。
    pub fn can_undo(&self) -> bool {
        !self.0.is_empty()
    }
}

// 同一步可能接触多个对象。只有第一个符合设置的结果会取走快照。
#[derive(Component)]
struct Pending {
    targets: Vec<InstanceHandle>,
    before: Option<Snapshot>,
}

fn prepare(
    added: On<Insert<StepInteractions>>,
    heroes: Query<(&InstanceHandle, &StepInteractions), With<Hero>>,
    mut commands: Commands,
) -> Result {
    let entity = added.entity;
    let (&hero, step) = heroes.get(entity)?;
    let StepTarget::Contact(first) = step.current else {
        return Ok(());
    };
    let origin = step.origin.clone();
    let targets = std::iter::once(first)
        .chain(step.remaining.iter().copied())
        .collect();
    // 在发出第一个 Interact 之前采集，否则恢复时会再次执行本次交互。
    commands.queue(
        move |world: &mut World| match Snapshot::before_step(world, hero, origin) {
            Ok(before) => {
                world.init_resource::<UndoHistory>();
                world.entity_mut(entity).insert(Pending {
                    targets,
                    before: Some(before),
                });
            }
            Err(error) => {
                tracing::error!(%error, "无法记录交互前的游戏进度");
                world.write_message(AppExit::error());
            }
        },
    );
    Ok(())
}

fn record(
    outcome: On<InteractionOutcome>,
    mut pending: Single<&mut Pending>,
    mut history: ResMut<UndoHistory>,
) {
    let source = match *outcome {
        InteractionOutcome::Battle(id) if BATTLE => id,
        InteractionOutcome::Pickup(id) if PICKUP => id,
        InteractionOutcome::Unlock(id) if UNLOCK => id,
        InteractionOutcome::Purchase(id) if PURCHASE => id,
        _ => return,
    };
    if pending.targets.contains(&source)
        && let Some(before) = pending.before.take()
    {
        history.0.push(before);
        tracing::debug!(
            map_id = source.map.0,
            ordinal = source.ordinal,
            count = history.0.len(),
            "已记录可撤回的交互"
        );
    }
}

// 商店打开后移动流程结束，仍需保留交易前的进度，直到玩家购买或离开。
fn discard_unused(hero: Single<(Entity, &HeroControl), With<Pending>>, mut commands: Commands) {
    let (id, control) = *hero;
    if !matches!(control, HeroControl::Interacting | HeroControl::Shopping) {
        commands.entity(id).remove::<Pending>();
    }
}

/// 恢复最近一次已记录的交互前的进度。没有记录时返回 false。
pub fn undo(world: &mut World) -> Result<bool> {
    let Some(mut history) = world.remove_resource::<UndoHistory>() else {
        return Ok(false);
    };
    let Some(before) = history.0.pop() else {
        return Ok(false);
    };
    // 读档和撤回都重建游戏世界，只有撤回保留更早的历史。
    before.restore(world)?;
    tracing::debug!(remaining = history.0.len(), "已撤回交互");
    world.insert_resource(history);
    Ok(true)
}
