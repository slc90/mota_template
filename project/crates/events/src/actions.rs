mod battle;
mod doors;
mod ordinary;

use crate::{DialogueQueue, Inventory, MenuAccess, Sourced};
pub(super) use battle::ResolveBattle;
use bevy::prelude::*;
pub(super) use doors::OpenDoor;
use mota_event::{Action, Describe, Emission};
use mota_map_index::InstanceHandle;
use mota_project_database::characters::Hero;
pub(super) use ordinary::*;
use std::marker::PhantomData;

/// 在事件流程中更改本局的菜单许可。
pub struct SetMenuAccess(pub MenuAccess);

impl Describe for SetMenuAccess {
    fn describe(&self) -> String {
        match self.0 {
            MenuAccess::Allowed => "允许打开游戏内菜单",
            MenuAccess::Forbidden => "禁止打开游戏内菜单",
        }
        .into()
    }
}

impl<M: mota_event::GameEvent> Action<M> for SetMenuAccess {
    type Params = ResMut<'static, MenuAccess>;

    fn execute(&self, _: &M, mut state: ResMut<MenuAccess>) -> Result {
        *state = self.0;
        Ok(())
    }
}

pub(super) struct SendEvent<T>(PhantomData<T>);
pub(super) fn emit<T: Sourced>() -> SendEvent<T> {
    SendEvent(PhantomData)
}
impl<T: Sourced> Describe for SendEvent<T> {
    fn describe(&self) -> String {
        format!("触发{}", T::TITLE.unwrap_or("后续事件"))
    }
}
impl<M: Sourced, T: Sourced + From<InstanceHandle>> Action<M> for SendEvent<T> {
    type Params = MessageWriter<'static, T>;
    fn execute(&self, msg: &M, mut writer: MessageWriter<T>) -> Result {
        writer.write(T::from(msg.source()));
        Ok(())
    }
    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<T>(None)]
    }
}

#[derive(Action)]
#[viewer("显示对话「{0}」")]
pub(super) struct Say(pub &'static str);
impl<M: Sourced> Action<M> for Say {
    type Params = ResMut<'static, DialogueQueue>;
    fn execute(&self, _: &M, mut state: ResMut<DialogueQueue>) -> Result {
        state.0.push_back(self.0.to_owned());
        Ok(())
    }
}

#[derive(Action)]
#[viewer("获得宝剑")]
pub(super) struct GiveSword;
impl<M: Sourced> Action<M> for GiveSword {
    type Params = Single<'static, 'static, &'static mut Inventory, With<Hero>>;
    fn execute(&self, _: &M, mut inventory: Single<&mut Inventory, With<Hero>>) -> Result {
        inventory.sword = true;
        Ok(())
    }
}

#[derive(Action)]
#[viewer("进入剧情")]
pub(super) struct BeginStory;
impl<M: Sourced> Action<M> for BeginStory {
    type Params = (
        Single<'static, 'static, (Entity, &'static mut crate::HeroControl), With<Hero>>,
        Commands<'static, 'static>,
    );
    fn execute(
        &self,
        _: &M,
        (hero, mut commands): bevy::ecs::system::SystemParamItem<Self::Params>,
    ) -> Result {
        let (id, mut control) = hero.into_inner();
        if matches!(
            *control,
            crate::HeroControl::Free | crate::HeroControl::Interacting
        ) {
            *control = crate::HeroControl::Story;
            commands
                .entity(id)
                .remove::<(crate::DirectionKeys, crate::StepInteractions)>();
        }
        Ok(())
    }
}

#[derive(Action)]
#[viewer("勇士恢复行动")]
pub(super) struct EndStory;
impl<M: Sourced> Action<M> for EndStory {
    type Params = Single<'static, 'static, &'static mut crate::HeroControl, With<Hero>>;
    fn execute(&self, _: &M, hero: Single<&mut crate::HeroControl, With<Hero>>) -> Result {
        let mut control = hero.into_inner();
        if *control == crate::HeroControl::Story {
            *control = crate::HeroControl::Free;
        }
        Ok(())
    }
}
