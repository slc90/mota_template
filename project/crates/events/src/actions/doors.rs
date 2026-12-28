use crate::{DoorOpened, Sourced, state::RemovedObjects};
use bevy::prelude::*;
use mota_event::{Action, Emission, EventTarget, Target};
use mota_map_index::{InstanceHandle, MapIndex};
use mota_project_database::terrains::YellowDoor;
use mota_project_maps::roles::{DragonSealDoor, VaultDoor};

pub(crate) trait DoorTarget: EventTarget {}
impl DoorTarget for DragonSealDoor {}
impl DoorTarget for VaultDoor {}

pub(crate) fn open(
    state: &mut RemovedObjects,
    id: InstanceHandle,
    writer: &mut MessageWriter<DoorOpened>,
) {
    if state.0.insert(id) {
        writer.write(DoorOpened(id));
    }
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
        Res<'static, MapIndex>,
        ResMut<'static, RemovedObjects>,
        MessageWriter<'static, DoorOpened>,
    );
    fn execute(
        &self,
        _: &M,
        (maps, mut state, mut writer): (
            Res<MapIndex>,
            ResMut<RemovedObjects>,
            MessageWriter<DoorOpened>,
        ),
    ) -> Result {
        for &door in self.selection.resolve(&maps)? {
            open(&mut state, door, &mut writer);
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
