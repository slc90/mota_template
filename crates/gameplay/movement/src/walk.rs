use crate::{DirectionKeys, MoveInput, Movement};
use bevy::{ecs::system::SystemParam, prelude::*};
use mota_battle::Hazards;
use mota_characters::{Facing, Hero, StepDuration};
use mota_control::HeroControl;
use mota_dialogue::DialogueQueue;
use mota_grid::{GridPosition, GridSize, MapSize};
use mota_interaction::{Interact, StepInteractions, StepTarget};
use mota_map_index::{CurrentMap, InstanceHandle};
use mota_monsters::Monster;
use mota_object::Passage;
use mota_travel::PendingTravel;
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
    /// 当前一步行走进度。
    pub fn progress(&self) -> f32 {
        self.elapsed.div_duration_f32(self.duration)
    }
}

#[derive(SystemParam)]
/// 当前楼层的通行与交互查询。
pub struct Floor<'w, 's> {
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
    companions: Query<
        'w,
        's,
        (&'static ChildOf, &'static GridPosition),
        (With<mota_characters::Joined>, Without<Hero>),
    >,
    plates: Query<
        'w,
        's,
        (
            &'static ChildOf,
            &'static GridPosition,
            &'static InstanceHandle,
        ),
        (With<mota_terrains::Plate>, Without<Hero>),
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
        let Some(root) = self.current.as_ref() else {
            return (true, targets);
        };
        let Ok((_, children)) = self.maps.get(root.0) else {
            return (true, targets);
        };
        if matches!(
            mota_characters::PARTY_MODE,
            mota_characters::PartyMode::Independent { blocking: true }
        ) && self
            .companions
            .iter()
            .any(|(parent, pos)| parent.parent() == root.0 && pos.x == cell.x && pos.y == cell.y)
        {
            return (true, targets);
        }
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
        origin: &GridPosition,
        mut targets: VecDeque<InstanceHandle>,
    ) {
        if let Some(target) = targets.pop_front() {
            *control = HeroControl::Interacting;
            self.commands.entity(id).insert(StepInteractions {
                origin: origin.clone(),
                current: StepTarget::Contact(target),
                remaining: targets,
            });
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
        self.commands.trigger(Movement::Step(direction));
        let target = self.adjacent(from, direction)?;
        let (blocked, targets) = self.inspect(&target, Passage::OnBump);
        if blocked {
            self.interact(id, control, from, targets);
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

/// 执行本次移动操作。
pub fn handle(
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
            _ if !can_act(*control, dialogue, travel) => continue,
            MoveInput::Turn => {
                *facing = facing.clockwise();
                floor.commands.trigger(Movement::Face(*facing));
            }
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

/// 推进步子并处理落脚。
pub fn advance(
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
    sources: Query<
        EntityRef,
        (
            Without<Hero>,
            Without<bevy::ecs::resource::IsResource>,
            Or<(With<Monster>, With<mota_terrains::Mechanism>)>,
        ),
    >,
    mut floor: Floor,
    dialogue: Res<DialogueQueue>,
    travel: Res<PendingTravel>,
) {
    let (id, mut position, mut facing, mut control, mut step, duration, mut keys) =
        hero.into_inner();
    step.elapsed += time.delta();
    while step.elapsed >= step.duration {
        let rest = step.elapsed - step.duration;
        let origin = std::mem::replace(&mut *position, step.target.clone());
        let (_, mut targets) = floor.inspect(&position, Passage::OnEnter);
        // 即使楼梯会结束本次移动，也要先松开起点，再压下落点。
        if let Some(map) = &floor.current {
            for cell in [&*position, &origin] {
                for (parent, at, &plate) in &floor.plates {
                    if parent.parent() == map.0 && at.x == cell.x && at.y == cell.y {
                        targets.push_front(plate);
                    }
                }
            }
        }
        if let Some(map) = &floor.current
            && let Ok((_, children)) = floor.maps.get(map.0)
            && let Some(hazards) = Hazards::at(
                &position,
                &sources
                    .iter_many(children.iter())
                    .flatten()
                    .filter_map(mota_battle::HazardSource::read)
                    .collect::<Vec<_>>(),
            )
        {
            *control = HeroControl::Interacting;
            floor.commands.entity(id).remove::<WalkStep>().insert((
                StepInteractions {
                    origin,
                    current: StepTarget::Hazard(hazards.source()),
                    remaining: targets,
                },
                hazards,
            ));
            return;
        }
        if !targets.is_empty() {
            floor.commands.entity(id).remove::<WalkStep>();
            floor.interact(id, &mut control, &origin, targets);
            return;
        }
        *control = HeroControl::Free;
        if can_act(*control, &dialogue, &travel)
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

/// 等本步交互的准备工作完成，再将第一个目标交给事件系统。
pub fn begin_interaction(
    step: Single<&StepInteractions, Added<StepInteractions>>,
    mut contacts: MessageWriter<Interact>,
    mut commands: Commands,
) {
    if let StepTarget::Contact(target) = step.current {
        contacts.write(Interact(target));
    } else if matches!(step.current, StepTarget::Hazard(_)) {
        commands.queue(Hazards::apply);
    }
}

/// 交互完成后决定是否续步。
pub fn finish(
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
    if can_act(*control, &dialogue, &travel)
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
/// 重新放置勇士时终止旧的移动。
pub fn on_placement(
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

/// 地图输入需要等待对话和传送交还操作权。
pub fn can_act(control: HeroControl, dialogue: &DialogueQueue, travel: &PendingTravel) -> bool {
    control == HeroControl::Free && dialogue.pending.is_empty() && travel.0.is_none()
}
