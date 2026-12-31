use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_characters::Hero;
use mota_event::{Action, Emission, EventTarget, Target};
use mota_interaction::{
    FinishInteraction, FloorObjects, Interact, InteractionOutcome, Sourced, StepInteractions,
    StepTarget,
};
use mota_inventory::Inventory;
use mota_map_index::InstanceHandle;
use mota_maps::roles::{DragonSealDoor, VaultDoor};
use mota_terrains::YellowDoor;

/// 可以作为开门目标的地图标记。
pub trait DoorTarget: EventTarget {}
impl DoorTarget for DragonSealDoor {}
impl DoorTarget for VaultDoor {}

fn open(
    commands: &mut Commands,
    entity: Entity,
    id: InstanceHandle,
    writer: &mut MessageWriter<DoorOpened>,
) {
    commands.entity(entity).despawn();
    writer.write(DoorOpened(id));
}

/// 打开目标门。
#[derive(Action)]
#[viewer("打开{target}")]
pub struct OpenDoor<T: DoorTarget> {
    target: T,
    selection: Target,
}
impl<T: DoorTarget> OpenDoor<T> {
    /// 打开唯一目标。
    pub fn one(target: T) -> Self {
        Self {
            target,
            selection: Target::one::<T>().requiring::<YellowDoor>(),
        }
    }
    /// 打开全部匹配目标。
    pub fn all(target: T) -> Self {
        Self {
            target,
            selection: Target::all::<T>().requiring::<YellowDoor>(),
        }
    }
}
impl<M: Sourced, T: DoorTarget> Action<M> for OpenDoor<T> {
    type Params = (
        Commands<'static, 'static>,
        Query<'static, 'static, (Entity, &'static InstanceHandle), (With<T>, With<YellowDoor>)>,
        MessageWriter<'static, DoorOpened>,
    );
    fn execute(
        &self,
        _: &M,
        (mut commands, doors, mut writer): SystemParamItem<Self::Params>,
    ) -> Result {
        for (entity, &id) in &doors {
            open(&mut commands, entity, id, &mut writer);
        }
        Ok(())
    }
    fn targets(&self) -> Vec<Target> {
        vec![self.selection]
    }
    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<DoorOpened>(Some(self.selection))]
    }
}

/// 用黄钥匙开门。
#[derive(Action)]
#[viewer("用黄钥匙开门")]
pub struct Unlock;
impl Action<Interact> for Unlock {
    type Params = (
        Query<'static, 'static, (), With<YellowDoor>>,
        Single<'static, 'static, &'static mut Inventory, With<Hero>>,
        Commands<'static, 'static>,
        FloorObjects<'static, 'static>,
        MessageWriter<'static, DoorOpened>,
        Query<'static, 'static, &'static mut StepInteractions, With<Hero>>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (doors, mut inventory, mut commands, floor, mut writer, mut interactions): SystemParamItem<
            Self::Params,
        >,
    ) -> Result {
        if inventory.yellow_keys > 0
            && let Some(entity) = floor.find(msg.0)
            && doors.contains(entity)
        {
            inventory.yellow_keys -= 1;
            if let Ok(mut step) = interactions.single_mut()
                && step.current == StepTarget::Contact(msg.0)
            {
                step.current = StepTarget::Opened(msg.0);
            }
            open(&mut commands, entity, msg.0, &mut writer);
            commands.trigger(InteractionOutcome::Unlock(msg.0));
        }
        Ok(())
    }
    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<DoorOpened>(None)]
    }
}

impl Action<DoorOpened> for FinishInteraction {
    type Params = Query<'static, 'static, &'static mut StepInteractions, With<Hero>>;
    fn execute(&self, msg: &DoorOpened, mut hero: SystemParamItem<Self::Params>) -> Result {
        if let Ok(mut step) = hero.single_mut()
            && step.current == StepTarget::Opened(msg.0)
        {
            step.current = StepTarget::Done;
        }
        Ok(())
    }
}

mota_interaction::message!(DoorOpened, "门由关闭变为打开。");

/// 已被随意门改成黄门的地图对象。
#[derive(Component, Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct ConvertedDoor;

impl ConvertedDoor {
    /// 使用随意门或恢复地图时应用同一转换。
    pub fn apply(mut entity: EntityWorldMut) {
        entity.insert(Self);
        YellowDoor::convert(entity);
    }
}
