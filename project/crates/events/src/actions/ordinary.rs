use super::doors;
use crate::{
    DoorOpened, Interact, Inventory, MonsterDefeated, PendingTravel, StepInteractions, StepTarget,
};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_event::{Action, Emission, EventTarget, Target};
use mota_map_index::{CurrentMap, InstanceHandle};
use mota_project_database::{
    attributes::{Defense, Experience, Gold, Health},
    characters::Hero,
    items::{Effect, ItemEffect},
    monsters::{Monster, Reward},
    terrains::YellowDoor,
};

/// 交互只接受当前楼层仍然存在的对象。
#[derive(bevy::ecs::system::SystemParam)]
pub(crate) struct FloorObjects<'w, 's> {
    current: Res<'w, CurrentMap>,
    children: Query<'w, 's, &'static Children>,
    objects: Query<'w, 's, (Entity, &'static InstanceHandle)>,
}

impl FloorObjects<'_, '_> {
    pub(super) fn find(&self, source: InstanceHandle) -> Option<Entity> {
        let children = self.children.get(self.current.0).ok()?;
        self.objects
            .iter_many(children.iter())
            .flatten()
            .find_map(|(entity, id)| (*id == source).then_some(entity))
    }
}

#[derive(Action)]
#[viewer("发放战斗奖励")]
pub(crate) struct GrantReward;
impl Action<MonsterDefeated> for GrantReward {
    type Params = (
        Single<'static, 'static, (&'static mut Gold, &'static mut Experience), With<Hero>>,
        FloorObjects<'static, 'static>,
        Query<'static, 'static, &'static Reward, With<Monster>>,
    );
    fn execute(
        &self,
        msg: &MonsterDefeated,
        (hero, floor, rewards): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0)
            && let Ok(reward) = rewards.get(entity)
        {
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
    type Params = (Commands<'static, 'static>, FloorObjects<'static, 'static>);
    fn execute(
        &self,
        msg: &MonsterDefeated,
        (mut commands, floor): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0) {
            commands.entity(entity).despawn();
        }
        Ok(())
    }
}

#[derive(Action)]
#[viewer("拾取道具")]
pub(crate) struct Collect;
impl Action<Interact> for Collect {
    type Params = (
        Commands<'static, 'static>,
        FloorObjects<'static, 'static>,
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
        Query<'static, 'static, &'static ItemEffect>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (mut commands, floor, hero, items): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0)
            && let Ok(effect) = items.get(entity)
        {
            commands.entity(entity).despawn();
            let (mut health, mut defense, mut inventory) = hero.into_inner();
            match effect.0 {
                Effect::Teleporter => inventory.teleporter = true,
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
            doors::open(&mut commands, entity, msg.0, &mut writer);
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
    type Params = (
        Query<'static, 'static, Entity, With<T>>,
        ResMut<'static, PendingTravel>,
        Single<'static, 'static, (Entity, &'static mut crate::HeroControl), With<Hero>>,
        Commands<'static, 'static>,
    );
    fn execute(
        &self,
        _: &Interact,
        (targets, mut pending, hero, mut commands): SystemParamItem<Self::Params>,
    ) -> Result {
        let target = targets
            .single()
            .map_err(|_| format!("找不到唯一的传送目标「{}」", self.0))?;
        pending.0 = Some(crate::TravelTarget::Object(target));
        let (id, mut control) = hero.into_inner();
        *control = crate::HeroControl::Travel;
        commands
            .entity(id)
            .remove::<(crate::StepInteractions, crate::DirectionKeys)>();
        Ok(())
    }
    fn targets(&self) -> Vec<Target> {
        vec![Target::one::<T>()]
    }
}

/// 仅结束当前步正在等待的目标，也允许直接发起与移动无关的交互。
#[derive(Action)]
#[viewer("完成本次交互")]
pub(crate) struct FinishInteraction;
impl Action<Interact> for FinishInteraction {
    type Params = Query<'static, 'static, &'static mut crate::StepInteractions, With<Hero>>;
    fn execute(&self, msg: &Interact, mut hero: SystemParamItem<Self::Params>) -> Result {
        if let Ok(mut step) = hero.single_mut()
            && step.current == StepTarget::Contact(msg.0)
        {
            step.current = StepTarget::Done;
        }
        Ok(())
    }
}

impl Action<MonsterDefeated> for FinishInteraction {
    type Params = Query<'static, 'static, &'static mut StepInteractions, With<Hero>>;
    fn execute(&self, msg: &MonsterDefeated, mut hero: SystemParamItem<Self::Params>) -> Result {
        if let Ok(mut step) = hero.single_mut()
            && step.current == StepTarget::Victory(msg.0)
        {
            step.current = StepTarget::Done;
        }
        Ok(())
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
