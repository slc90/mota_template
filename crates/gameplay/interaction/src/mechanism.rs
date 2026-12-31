use crate::{FinishInteraction, Interact, InteractionOutcome, StepInteractions, StepTarget};
use bevy::{
    ecs::system::{SystemParam, SystemParamItem},
    prelude::*,
};
use mota_characters::{Hero, Joined, PARTY_MODE, PartyMode};
use mota_control::HeroControl;
use mota_event::{Action, Condition, Emission, EventTarget, GameEvent, Target};
use mota_grid::GridPosition;
use mota_map_index::InstanceHandle;
use mota_terrains::{Active, Mechanism, Plate};

crate::message!(
    PlateChanged,
    "第一名勇士站上踏板或最后一名勇士离开。",
    "踏板起落"
);
crate::message!(SwitchChanged, "勇士拨动开关。", "拨动开关");

/// 只按实际站位判断压力。结伴时其余角色保留的个人坐标不参与判定。
#[derive(SystemParam)]
pub struct Occupants<'w, 's> {
    heroes: Query<'w, 's, (&'static ChildOf, &'static GridPosition, Has<Hero>), With<Joined>>,
}

impl Occupants<'_, '_> {
    fn pressed(&self, floor: &ChildOf, pos: &GridPosition) -> bool {
        self.heroes.iter().any(|(parent, cell, controlled)| {
            (controlled || PARTY_MODE != PartyMode::Together)
                && floor == parent
                && cell.x == pos.x
                && cell.y == pos.y
        })
    }
}

/// 同一踏板站上第二人或仍有人留在原地时，不再通知联动对象。
#[derive(Action)]
#[viewer("按勇士所在位置更新踏板")]
pub struct CheckPlate;

type Plates<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static InstanceHandle,
        &'static ChildOf,
        &'static GridPosition,
        &'static Active,
    ),
    With<Plate>,
>;

/// 由踏板位置和勇士占位产生状态变化消息。
#[derive(SystemParam)]
pub struct Pressure<'w, 's> {
    plates: Plates<'w, 's>,
    occupants: Occupants<'w, 's>,
    changed: MessageWriter<'w, PlateChanged>,
    commands: Commands<'w, 's>,
}

impl Pressure<'_, '_> {
    fn update(&mut self, target: Option<InstanceHandle>) -> bool {
        let mut changed = false;
        for (id, &handle, root, cell, state) in &self.plates {
            if target.is_some_and(|t| t != handle) {
                continue;
            }
            let down = self.occupants.pressed(root, cell);
            if down != state.0 {
                self.commands.entity(id).insert(Active(down));
                self.changed.write(PlateChanged(handle));
                changed = true;
            }
        }
        changed
    }
}

/// 开局或传送后，按实际站位更新踏板，不额外生成撤回记录。
pub fn relocated(mut pressure: Pressure, mut hero: Single<&mut HeroControl, With<Hero>>) {
    if pressure.update(None) {
        **hero = HeroControl::Interacting;
    }
}

fn wait_for_link(step: &mut StepInteractions, commands: &mut Commands, source: InstanceHandle) {
    step.current = StepTarget::Mechanism(source);
    commands.trigger(InteractionOutcome::Mechanism(source));
}

impl Action<Interact> for CheckPlate {
    type Params = (
        Pressure<'static, 'static>,
        Single<'static, 'static, &'static mut StepInteractions, With<Hero>>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (mut pressure, mut step): SystemParamItem<Self::Params>,
    ) -> Result {
        if pressure.update(Some(msg.0)) {
            wait_for_link(&mut step, &mut pressure.commands, msg.0);
        }
        Ok(())
    }
    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<PlateChanged>(None)]
    }
}

/// 碰触一次只切换一次开关。
#[derive(Action)]
#[viewer("拨动开关")]
pub struct ToggleSwitch;
impl Action<Interact> for ToggleSwitch {
    type Params = (
        Query<
            'static,
            'static,
            (
                Entity,
                &'static InstanceHandle,
                &'static Active,
                &'static Mechanism,
            ),
        >,
        Single<'static, 'static, &'static mut StepInteractions, With<Hero>>,
        MessageWriter<'static, SwitchChanged>,
        Commands<'static, 'static>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (devices, mut step, mut changed, mut commands): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some((id, _, state, _)) = devices
            .iter()
            .find(|(_, handle, _, kind)| **handle == msg.0 && **kind == Mechanism::Switch)
        {
            commands.entity(id).insert(Active(!state.0));
            changed.write(SwitchChanged(msg.0));
            wait_for_link(&mut step, &mut commands, msg.0);
        }
        Ok(())
    }
    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<SwitchChanged>(None)]
    }
}

/// 同一组踏板全部按下，或同一组开关全部打开。
pub struct AllActive<T: EventTarget>(pub T);
impl<M: GameEvent, T: EventTarget> Condition<M> for AllActive<T> {
    fn check(&self, _: &M, world: &World) -> bool {
        let Some(mut query) = world.try_query_filtered::<&Active, With<T>>() else {
            return false;
        };
        let mut states = query.iter(world);
        states.next().is_some_and(|s| s.0) && states.all(|s| s.0)
    }
}

/// 改变整组机关，不受当前楼层限制。文案描述本次具体联动。
pub struct SetMechanism<T: EventTarget> {
    target: T,
    active: bool,
    description: &'static str,
}
impl<T: EventTarget> SetMechanism<T> {
    /// 指定角色、目标状态和面向制作者的行为说明。
    pub fn new(target: T, active: bool, description: &'static str) -> Self {
        Self {
            target,
            active,
            description,
        }
    }
}
impl<T: EventTarget> mota_event::Describe for SetMechanism<T> {
    fn describe(&self) -> String {
        format!("{}{}", self.description, self.target)
    }
}
impl<M: GameEvent, T: EventTarget> Action<M> for SetMechanism<T> {
    type Params = (
        Query<'static, 'static, (Entity, &'static Active), With<T>>,
        Commands<'static, 'static>,
    );
    fn execute(&self, _: &M, (targets, mut commands): SystemParamItem<Self::Params>) -> Result {
        for (entity, state) in &targets {
            if state.0 != self.active {
                commands.entity(entity).insert(Active(self.active));
            }
        }
        Ok(())
    }
    fn targets(&self) -> Vec<Target> {
        vec![Target::all::<T>().requiring::<Mechanism>()]
    }
}

macro_rules! finish {
    ($event:ty) => {
        impl Action<$event> for FinishInteraction {
            type Params = Single<
                'static,
                'static,
                (
                    &'static mut HeroControl,
                    Option<&'static mut StepInteractions>,
                ),
                With<Hero>,
            >;
            fn execute(&self, msg: &$event, hero: SystemParamItem<Self::Params>) -> Result {
                let (mut control, step) = hero.into_inner();
                if let Some(mut step) = step {
                    if step.current == StepTarget::Mechanism(msg.0) {
                        step.current = StepTarget::Done;
                    }
                } else if *control == HeroControl::Interacting {
                    // 直接传送不创建行走步骤。
                    *control = HeroControl::Free;
                }
                Ok(())
            }
        }
    };
}
finish!(PlateChanged);
finish!(SwitchChanged);
