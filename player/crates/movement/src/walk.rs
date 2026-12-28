use super::MoveInput;
use bevy::{ecs::system::SystemParam, input::keyboard::KeyboardFocusLost, prelude::*};
use mota_map::{GridPosition, GridSize, MapSize};
use mota_map_index::CurrentMap;
use mota_project::{
    Facing, Hero, Passage, StepDuration,
    game::{DialogueQueue, HeldDirection, HeroControl, PendingTravel},
};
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
    pub(super) fn progress(&self) -> f32 {
        self.elapsed.div_duration_f32(self.duration)
    }
}

#[derive(SystemParam)]
pub(super) struct Floor<'w, 's> {
    current: Option<Res<'w, CurrentMap>>,
    maps: Query<'w, 's, (&'static MapSize, &'static Children)>,
    objects:
        Query<'w, 's, (&'static GridPosition, &'static GridSize, &'static Passage), Without<Hero>>,
}

impl Floor<'_, '_> {
    fn step(
        &self,
        from: &GridPosition,
        direction: Facing,
        duration: &StepDuration,
    ) -> Option<WalkStep> {
        let (size, children) = self.maps.get(self.current.as_ref()?.0).ok()?;
        let delta = direction.offset();
        let target = GridPosition {
            x: from.x.checked_add_signed(delta.x)?,
            y: from.y.checked_add_signed(delta.y)?,
        };
        if target.x >= size.width || target.y >= size.height {
            return None;
        }
        for (position, area, passage) in self.objects.iter_many(children.iter()).flatten() {
            if *passage != Passage::OnEnter && area.contains(position, &target) {
                return None;
            }
        }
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
            Option<&HeldDirection>,
        ),
        With<Hero>,
    >,
    dialogue: Option<Res<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
    floor: Floor,
    mut commands: Commands,
) {
    for input in inputs.read() {
        let (
            Ok((id, mut facing, mut control, position, duration, held)),
            Some(dialogue),
            Some(travel),
        ) = (hero.single_mut(), dialogue.as_deref(), travel.as_deref())
        else {
            continue;
        };
        match *input {
            MoveInput::Release(direction) => {
                if held.is_some_and(|held| held.0 == direction) {
                    commands.entity(id).remove::<HeldDirection>();
                }
            }
            _ if !control.can_act(dialogue, travel) => continue,
            MoveInput::Turn => *facing = facing.clockwise(),
            MoveInput::Start(direction) => {
                *facing = direction;
                if let Some(step) = floor.step(position, direction, duration) {
                    *control = HeroControl::Moving;
                    commands.entity(id).insert((step, HeldDirection(direction)));
                }
            }
        }
    }
}

pub(super) fn release_focus(
    mut lost: MessageReader<KeyboardFocusLost>,
    held: Query<Entity, (With<Hero>, With<HeldDirection>)>,
    mut commands: Commands,
) {
    if lost.read().next().is_some()
        && let Ok(id) = held.single()
    {
        commands.entity(id).remove::<HeldDirection>();
    }
}

pub(super) fn advance(
    hero: Single<
        (
            Entity,
            &mut GridPosition,
            &mut HeroControl,
            &mut WalkStep,
            &StepDuration,
            Option<&HeldDirection>,
        ),
        With<Hero>,
    >,
    time: Res<Time>,
    floor: Floor,
    dialogue: Res<DialogueQueue>,
    travel: Res<PendingTravel>,
    mut commands: Commands,
) {
    let (id, mut position, mut control, mut step, duration, held) = hero.into_inner();
    step.elapsed += time.delta();
    while step.elapsed >= step.duration {
        let rest = step.elapsed - step.duration;
        *position = step.target.clone();
        *control = HeroControl::Free;
        if control.can_act(&dialogue, &travel)
            && let Some(held) = held
            && let Some(mut next) = floor.step(&position, held.0, duration)
        {
            next.elapsed = rest;
            *step = next;
            *control = HeroControl::Moving;
        } else {
            commands.entity(id).remove::<(WalkStep, HeldDirection)>();
            break;
        }
    }
}
