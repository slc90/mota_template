use crate::checkpoint::{self, Checkpoint};
use bevy::prelude::*;
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_game_audio::BackgroundMusic;
use mota_interaction::{InteractionOutcome, StepInteractions, StepTarget};
use mota_map_index::InstanceHandle;
use mota_settings::undo::*;
use std::collections::VecDeque;

/// 记录勇士直接触发的交互，后续机关和剧情不单独记录。
pub struct UndoPlugin;

/// 本次战败已有对应的撤回记录，等事件调度结束后恢复。
#[derive(Component)]
pub struct AutoUndoDefeat;

impl Plugin for UndoPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(checkpoint::removed)
            .add_observer(prepare)
            .add_observer(record)
            .add_systems(PostUpdate, discard_unused);
    }
}

/// 本局可逐次撤回的交互记录，独立于手动存档。
#[derive(Resource, Default)]
pub struct UndoHistory(VecDeque<UndoPoint>);

struct UndoPoint {
    checkpoint: Checkpoint,
    music: BackgroundMusic,
}

impl UndoHistory {
    /// 玩家当前是否有可撤回的交互。
    pub fn can_undo(&self) -> bool {
        !self.0.is_empty()
    }

    fn push(&mut self, before: UndoPoint, auto_undo: bool) {
        self.0.push_back(before);
        // 战败时本步会立即出队，不占用手动撤回的名额。
        if !auto_undo && self.0.len() > MAX_UNDO_STEPS {
            self.0.pop_front();
        }
    }
}

/// 在菜单操作通过可用性判断后调用。回放只执行操作，游玩时成功后才提交撤回点和录像步骤。
pub(super) fn menu_action(
    world: &mut World,
    hero: Entity,
    step: crate::Step,
    undoable: bool,
    apply: impl FnOnce(&mut World) -> Result,
) -> Result {
    if world.contains_resource::<crate::Route>() {
        return apply(world);
    }
    let before = if undoable {
        Some(UndoPoint {
            checkpoint: Checkpoint::current(world, hero)?,
            music: *world.resource::<BackgroundMusic>(),
        })
    } else {
        None
    };
    apply(world)?;
    if let Some(point) = before {
        world
            .get_resource_or_init::<UndoHistory>()
            .push(point, false);
    }
    if let Some(mut recording) = world.get_resource_mut::<crate::Recording>() {
        recording.menu_action(step, undoable);
    }
    Ok(())
}

// 同一步可能接触多个对象。只有第一个符合设置的结果会取走快照。
#[derive(Component)]
pub(super) struct Pending {
    targets: Vec<InstanceHandle>,
    before: Option<UndoPoint>,
}

fn prepare(
    added: On<Insert<StepInteractions>>,
    route: Option<Res<crate::Route>>,
    heroes: Query<(&InstanceHandle, &StepInteractions), With<Hero>>,
    mut commands: Commands,
) -> Result {
    if route.is_some() {
        return Ok(());
    }
    let entity = added.entity;
    let (&hero, step) = heroes.get(entity)?;
    let (StepTarget::Contact(first) | StepTarget::Hazard(first)) = step.current else {
        return Ok(());
    };
    let origin = step.origin.clone();
    let targets = std::iter::once(first)
        .chain(step.remaining.iter().copied())
        .collect();
    // 在发出第一个 Interact 之前采集，否则恢复时会再次执行本次交互。
    commands.queue(move |world: &mut World| {
        match Checkpoint::capture(world, entity, hero, origin) {
            Ok(before) => {
                world.init_resource::<UndoHistory>();
                let music = *world.resource::<BackgroundMusic>();
                world.entity_mut(entity).insert(Pending {
                    targets,
                    before: Some(UndoPoint {
                        checkpoint: before,
                        music,
                    }),
                });
            }
            Err(error) => {
                tracing::error!(%error, "无法记录交互前的游戏进度");
                world.write_message(AppExit::error());
            }
        }
    });
    Ok(())
}

fn record(
    outcome: On<InteractionOutcome>,
    hero: Single<(Entity, &HeroControl, &mut Pending)>,
    mut history: ResMut<UndoHistory>,
    recording: Option<ResMut<crate::Recording>>,
    mut commands: Commands,
) {
    let source = match *outcome {
        InteractionOutcome::Hazard(id) | InteractionOutcome::Battle(id) if BATTLE => id,
        InteractionOutcome::Pickup(id) if PICKUP => id,
        InteractionOutcome::Unlock(id) if UNLOCK => id,
        InteractionOutcome::Mechanism(id) if MECHANISM => id,
        InteractionOutcome::Purchase(id) if PURCHASE => id,
        InteractionOutcome::Story(id) if STORY => id,
        _ => return,
    };
    let (entity, control, mut pending) = hero.into_inner();
    if !pending.targets.contains(&source) {
        return;
    }
    let auto_undo = AUTO_UNDO_DEFEAT
        && matches!(*outcome, InteractionOutcome::Battle(_))
        && *control == HeroControl::Defeated;
    if let Some(before) = pending.before.take() {
        history.push(before, auto_undo);
        if let Some(mut recording) = recording {
            recording.mark();
        }
        tracing::debug!(
            map_id = source.map.0,
            ordinal = source.ordinal,
            count = history.0.len(),
            "已记录可撤回的交互"
        );
    }
    // 同一步的其他目标可能已经保存了这份快照。
    if auto_undo {
        commands.entity(entity).insert(AutoUndoDefeat);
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
    let Some(mut history) = world.get_resource_mut::<UndoHistory>() else {
        return Ok(false);
    };
    let Some(before) = history.0.pop_back() else {
        return Ok(false);
    };
    let remaining = history.0.len();
    before.checkpoint.restore(world)?;
    world.insert_resource(before.music);
    crate::Recording::rewind(world)?;
    tracing::debug!(remaining, "已撤回交互");
    Ok(true)
}
