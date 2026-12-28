use super::MoveInput;
use bevy::{ecs::system::SystemParam, input::keyboard::KeyboardFocusLost, prelude::*};
use mota_map::{GridPosition, GridSize, MapSize};
use mota_map_index::{CurrentMap, InstanceHandle};
use mota_project::{
    Facing, Hero, Monster, Passage, StepDuration,
    game::{
        DialogueQueue, DirectionKeys, HeroControl, Interact, PendingTravel, StepInteractions,
        StepTarget,
    },
};
use std::collections::VecDeque;
use std::time::Duration;

/// 一步尚未走完时，逻辑坐标仍停在起点。
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct WalkStep {
    target: GridPosition,
    duration: Duration,
    elapsed: Duration,
}

impl WalkStep {
    /// 行走动画在当前步内的序列位置。
    pub fn sequence_index(&self) -> usize {
        Hero::sequence_index(self.progress())
    }

    pub(super) fn progress(&self) -> f32 {
        self.elapsed.div_duration_f32(self.duration)
    }
}

#[derive(SystemParam)]
pub(super) struct Floor<'w, 's> {
    current: Option<Res<'w, CurrentMap>>,
    maps: Query<'w, 's, (&'static MapSize, &'static Children)>,
    objects: Query<
        'w,
        's,
        (
            &'static GridPosition,
            &'static GridSize,
            &'static Passage,
            &'static InstanceHandle,
            Option<&'static Monster>,
        ),
        Without<Hero>,
    >,
    contacts: MessageWriter<'w, Interact>,
    commands: Commands<'w, 's>,
}

impl Floor<'_, '_> {
    fn adjacent(&self, from: &GridPosition, direction: Facing) -> Option<GridPosition> {
        let (size, _) = self.maps.get(self.current.as_ref()?.0).ok()?;
        let delta = direction.offset();
        let target = GridPosition {
            x: from.x.checked_add_signed(delta.x)?,
            y: from.y.checked_add_signed(delta.y)?,
        };
        (target.x < size.width && target.y < size.height).then_some(target)
    }

    // 只保留本次接触的对象，绘制顺序和 Viewer 图层不参与通行判定。
    fn inspect(&self, cell: &GridPosition, mode: Passage) -> (bool, VecDeque<InstanceHandle>) {
        let mut targets = VecDeque::new();
        let Some((_, children)) = self
            .current
            .as_ref()
            .and_then(|root| self.maps.get(root.0).ok())
        else {
            return (true, targets);
        };
        let mut blocked = false;
        for (position, area, &passage, &handle, monster) in
            self.objects.iter_many(children.iter()).flatten()
        {
            if area.contains(position, cell) {
                blocked |= passage != Passage::OnEnter;
                if passage == mode && monster.is_none_or(|m| m.triggers_at(position, cell)) {
                    targets.push_back(handle);
                }
            }
        }
        (blocked, targets)
    }

    fn interact(
        &mut self,
        id: Entity,
        control: &mut HeroControl,
        mut targets: VecDeque<InstanceHandle>,
    ) {
        if let Some(target) = targets.pop_front() {
            *control = HeroControl::Interacting;
            self.commands.entity(id).insert(StepInteractions {
                current: StepTarget::Contact(target),
                remaining: targets,
            });
            self.contacts.write(Interact(target));
        }
    }

    // 普通落脚和拾取后的续步都在这里选方向，受阻时也保留新的朝向。
    fn resume(
        &mut self,
        id: Entity,
        control: &mut HeroControl,
        position: &GridPosition,
        facing: &mut Facing,
        keys: Option<&mut DirectionKeys>,
        duration: &StepDuration,
    ) -> Option<WalkStep> {
        *facing = keys?.take_next()?;
        self.step(id, control, position, *facing, duration)
    }

    fn step(
        &mut self,
        id: Entity,
        control: &mut HeroControl,
        from: &GridPosition,
        direction: Facing,
        duration: &StepDuration,
    ) -> Option<WalkStep> {
        let target = self.adjacent(from, direction)?;
        let (blocked, targets) = self.inspect(&target, Passage::OnBump);
        if blocked {
            self.interact(id, control, targets);
            return None;
        }
        *control = HeroControl::Moving;
        Some(WalkStep {
            target,
            duration: Duration::from_millis(duration.0.get().into()),
            elapsed: Duration::ZERO,
        })
    }
}

pub(super) fn handle(
    mut inputs: MessageReader<MoveInput>,
    mut hero: Query<
        (
            Entity,
            &mut Facing,
            &mut HeroControl,
            &GridPosition,
            &StepDuration,
            Option<&mut DirectionKeys>,
        ),
        With<Hero>,
    >,
    dialogue: Option<Res<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
    mut floor: Floor,
) {
    for input in inputs.read() {
        let (
            Ok((id, mut facing, mut control, position, duration, keys)),
            Some(dialogue),
            Some(travel),
        ) = (hero.single_mut(), dialogue.as_deref(), travel.as_deref())
        else {
            continue;
        };
        match *input {
            MoveInput::Release(direction) => {
                if let Some(mut keys) = keys {
                    keys.release(direction);
                }
            }
            MoveInput::Start(direction) if *control == HeroControl::Moving => {
                if let Some(mut keys) = keys {
                    keys.press(direction);
                } else {
                    // 窗口重新获得焦点后，允许用新的按键接续未走完的步子。
                    let mut keys = DirectionKeys::default();
                    keys.press(direction);
                    floor.commands.entity(id).insert(keys);
                }
            }
            _ if !control.can_act(dialogue, travel) => continue,
            MoveInput::Turn => *facing = facing.clockwise(),
            MoveInput::Start(direction) => {
                *facing = direction;
                if let Some(step) = floor.step(id, &mut control, position, direction, duration) {
                    floor
                        .commands
                        .entity(id)
                        .insert((step, DirectionKeys::starting(direction)));
                }
            }
        }
    }
}

pub(super) fn release_focus(
    mut lost: MessageReader<KeyboardFocusLost>,
    held: Query<Entity, (With<Hero>, With<DirectionKeys>)>,
    mut commands: Commands,
) {
    if lost.read().next().is_some()
        && let Ok(id) = held.single()
    {
        commands.entity(id).remove::<DirectionKeys>();
    }
}

pub(super) fn advance(
    hero: Single<
        (
            Entity,
            &mut GridPosition,
            &mut Facing,
            &mut HeroControl,
            &mut WalkStep,
            &StepDuration,
            Option<&mut DirectionKeys>,
        ),
        With<Hero>,
    >,
    time: Res<Time>,
    mut floor: Floor,
    dialogue: Res<DialogueQueue>,
    travel: Res<PendingTravel>,
) {
    let (id, mut position, mut facing, mut control, mut step, duration, mut keys) =
        hero.into_inner();
    step.elapsed += time.delta();
    while step.elapsed >= step.duration {
        let rest = step.elapsed - step.duration;
        *position = step.target.clone();
        let (_, targets) = floor.inspect(&position, Passage::OnEnter);
        if !targets.is_empty() {
            floor.commands.entity(id).remove::<WalkStep>();
            floor.interact(id, &mut control, targets);
            return;
        }
        *control = HeroControl::Free;
        if control.can_act(&dialogue, &travel)
            && let Some(mut next) = floor.resume(
                id,
                &mut control,
                &position,
                &mut facing,
                keys.as_deref_mut(),
                duration,
            )
        {
            next.elapsed = rest;
            *step = next;
        } else {
            floor
                .commands
                .entity(id)
                .remove::<(WalkStep, DirectionKeys)>();
            return;
        }
    }
}

pub(super) fn finish(
    hero: Single<
        (
            Entity,
            &GridPosition,
            &mut Facing,
            &mut HeroControl,
            &mut StepInteractions,
            &StepDuration,
            Option<&mut DirectionKeys>,
        ),
        With<Hero>,
    >,
    mut floor: Floor,
    dialogue: Res<DialogueQueue>,
    travel: Res<PendingTravel>,
) {
    let (id, position, mut facing, mut control, mut interactions, duration, mut keys) =
        hero.into_inner();
    if *control != HeroControl::Interacting {
        floor
            .commands
            .entity(id)
            .remove::<(StepInteractions, DirectionKeys)>();
        return;
    }
    if interactions.current != StepTarget::Done {
        return;
    }
    if let Some(target) = interactions.remaining.pop_front() {
        interactions.current = StepTarget::Contact(target);
        floor.contacts.write(Interact(target));
        return;
    }
    floor.commands.entity(id).remove::<StepInteractions>();
    *control = HeroControl::Free;
    if control.can_act(&dialogue, &travel)
        && let Some(next) = floor.resume(
            id,
            &mut control,
            position,
            &mut facing,
            keys.as_deref_mut(),
            duration,
        )
    {
        floor.commands.entity(id).insert(next);
    } else {
        floor.commands.entity(id).remove::<DirectionKeys>();
    }
}

// 直接放置勇士会重新插入坐标；正常行走在落脚时原地修改坐标。
// 只在新落点实际生效后终止旧步子，保留传送或剧情已经接管的操作权。
pub(super) fn on_placement(
    placed: On<Insert<GridPosition>>,
    mut heroes: Query<
        &mut HeroControl,
        (
            With<Hero>,
            Or<(With<WalkStep>, With<DirectionKeys>, With<StepInteractions>)>,
        ),
    >,
    mut commands: Commands,
) {
    let Ok(mut control) = heroes.get_mut(placed.entity) else {
        return;
    };
    commands
        .entity(placed.entity)
        .remove::<(WalkStep, DirectionKeys, StepInteractions)>();
    if matches!(*control, HeroControl::Moving | HeroControl::Interacting) {
        *control = HeroControl::Free;
    }
}
