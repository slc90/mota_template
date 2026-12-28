use crate::{DoorOpened, Sourced};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_event::{Action, Emission, EventTarget, Target};
use mota_map_index::InstanceHandle;
use mota_project_database::terrains::YellowDoor;
use mota_project_maps::roles::{DragonSealDoor, VaultDoor};

pub(crate) trait DoorTarget: EventTarget {}
impl DoorTarget for DragonSealDoor {}
impl DoorTarget for VaultDoor {}

pub(crate) fn open(
    commands: &mut Commands,
    entity: Entity,
    id: InstanceHandle,
    writer: &mut MessageWriter<DoorOpened>,
) {
    commands.entity(entity).despawn();
    writer.write(DoorOpened(id));
}

#[derive(Action)]
#[viewer("打开{target}")]
pub(crate) struct OpenDoor<T: DoorTarget> {
    target: T,
    selection: Target,
}
impl<T: DoorTarget> OpenDoor<T> {
    pub(crate) fn one(target: T) -> Self {
        Self {
            target,
            selection: Target::one::<T>().requiring::<YellowDoor>(),
        }
    }
    pub(crate) fn all(target: T) -> Self {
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
