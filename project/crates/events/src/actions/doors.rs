use crate::{Adventure, DoorOpened, Sourced};
use bevy::prelude::*;
use mota_event::{Action, Emission, EventTarget, Target};
use mota_map_index::{InstanceHandle, MapIndex};
use mota_project_database::terrains::YellowDoor;
use mota_project_maps::roles::{DragonSealDoor, VaultDoor};

pub(crate) trait DoorTarget: EventTarget {}
impl DoorTarget for DragonSealDoor {}
impl DoorTarget for VaultDoor {}

pub(crate) fn open(
    state: &mut Adventure,
    id: InstanceHandle,
    writer: &mut MessageWriter<DoorOpened>,
) {
    if state.removed.insert(id) {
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
            selection: Target::one::<T>(),
        }
    }
    pub(crate) fn all(target: T) -> Self {
        Self {
            target,
            selection: Target::all::<T>(),
        }
    }
}
impl<M: Sourced, T: DoorTarget> Action<M> for OpenDoor<T> {
    type Params = (
        Res<'static, MapIndex>,
        ResMut<'static, Adventure>,
        MessageWriter<'static, DoorOpened>,
    );
    fn execute(
        &self,
        _: &M,
        (maps, mut state, mut writer): (
            Res<MapIndex>,
            ResMut<Adventure>,
            MessageWriter<DoorOpened>,
        ),
    ) -> Result {
        let doors = self.selection.resolve(&maps)?;
        if !doors
            .iter()
            .all(|id| maps.with::<YellowDoor>().contains(id))
        {
            return Err(format!("「{}」标记在非门对象上", self.target).into());
        }
        for &door in doors {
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
