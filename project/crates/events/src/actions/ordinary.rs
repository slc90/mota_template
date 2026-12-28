use super::doors;
use crate::{
    DoorOpened, Interact, Inventory, MonsterDefeated, PendingTravel, state::RemovedObjects,
};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_event::{Action, Emission, EventTarget, Target};
use mota_map_index::{InstanceHandle, MapIndex};
use mota_project_database::{
    attributes::{Defense, Experience, Gold, Health},
    characters::Hero,
    items::{Effect, ItemEffect},
    monsters::Reward,
    terrains::YellowDoor,
};

#[derive(Action)]
#[viewer("发放战斗奖励")]
pub(crate) struct GrantReward;
impl Action<MonsterDefeated> for GrantReward {
    type Params = (
        Single<'static, 'static, (&'static mut Gold, &'static mut Experience), With<Hero>>,
        Query<'static, 'static, (&'static InstanceHandle, &'static Reward)>,
    );
    fn execute(
        &self,
        msg: &MonsterDefeated,
        (hero, rewards): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some((_, reward)) = rewards.iter().find(|(id, _)| **id == msg.0) {
            let (mut gold, mut experience) = hero.into_inner();
            gold.0 += reward.gold;
            experience.0 += reward.experience;
        }
        Ok(())
    }
}

#[derive(Action)]
#[viewer("移除怪物")]
pub(crate) struct RemoveMonster;
impl Action<MonsterDefeated> for RemoveMonster {
    type Params = ResMut<'static, RemovedObjects>;
    fn execute(&self, msg: &MonsterDefeated, mut state: ResMut<RemovedObjects>) -> Result {
        state.0.insert(msg.0);
        Ok(())
    }
}

#[derive(Action)]
#[viewer("拾取道具")]
pub(crate) struct Collect;
impl Action<Interact> for Collect {
    type Params = (
        ResMut<'static, RemovedObjects>,
        Single<
            'static,
            'static,
            (
                &'static mut Health,
                &'static mut Defense,
                &'static mut Inventory,
            ),
            With<Hero>,
        >,
        Query<'static, 'static, (&'static InstanceHandle, &'static ItemEffect)>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (mut state, hero, items): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some((_, effect)) = items.iter().find(|(id, _)| **id == msg.0)
            && state.0.insert(msg.0)
        {
            let (mut health, mut defense, mut inventory) = hero.into_inner();
            match effect.0 {
                Effect::UnlockYellowDoor => inventory.yellow_keys += 1,
                Effect::Health(n) => health.0 += n,
                Effect::Defense(n) => defense.0 += n,
            }
        }
        Ok(())
    }
}

#[derive(Action)]
#[viewer("用黄钥匙开门")]
pub(crate) struct Unlock;
impl Action<Interact> for Unlock {
    type Params = (
        Res<'static, MapIndex>,
        Single<'static, 'static, &'static mut Inventory, With<Hero>>,
        ResMut<'static, RemovedObjects>,
        MessageWriter<'static, DoorOpened>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (maps, mut inventory, mut state, mut writer): SystemParamItem<Self::Params>,
    ) -> Result {
        if maps.with::<YellowDoor>().contains(&msg.0)
            && inventory.yellow_keys > 0
            && !state.0.contains(&msg.0)
        {
            inventory.yellow_keys -= 1;
            doors::open(&mut state, msg.0, &mut writer);
        }
        Ok(())
    }
    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<DoorOpened>(None)]
    }
}

#[derive(Action)]
#[viewer("前往{0}")]
pub(crate) struct Travel<T: EventTarget>(pub T);
impl<T: EventTarget> Action<Interact> for Travel<T> {
    type Params = (Res<'static, MapIndex>, ResMut<'static, PendingTravel>);
    fn execute(&self, _: &Interact, (maps, mut state): SystemParamItem<Self::Params>) -> Result {
        state.0 = Target::one::<T>().resolve(&maps)?.first().copied();
        Ok(())
    }
    fn targets(&self) -> Vec<Target> {
        vec![Target::one::<T>()]
    }
}
