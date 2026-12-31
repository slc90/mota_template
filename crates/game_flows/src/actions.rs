use bevy::prelude::*;
use mota_characters::Hero;
use mota_control::{ControlOwner, HeroControl};
use mota_event::{Action, Describe, Emission, FlowId};
use mota_interaction::Sourced;
use mota_map_index::InstanceHandle;
use std::marker::PhantomData;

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

/// 发出剧情消息时就接管勇士，避免下一帧开始剧情前插入其他操作。
pub(super) struct StartStory<T>(PhantomData<T>, Option<fn(&FlowId) -> bool>);

pub(super) fn story<T: Sourced>() -> StartStory<T> {
    StartStory(PhantomData, None)
}

impl<T> StartStory<T> {
    /// 编写者显式允许这一段剧情与指定的上游剧情共用操作权。
    pub(super) fn alongside<P: Sourced>(mut self) -> Self {
        self.1 = Some(FlowId::is::<P>);
        self
    }
}

impl<T: Sourced> Describe for StartStory<T> {
    fn describe(&self) -> String {
        format!("进入剧情「{}」", T::TITLE.unwrap_or("后续剧情"))
    }
}

impl<M: Sourced, T: Sourced + From<InstanceHandle>> Action<M> for StartStory<T> {
    type Params = (
        Single<
            'static,
            'static,
            (
                Entity,
                &'static mut HeroControl,
                Option<&'static mut ControlOwner>,
            ),
            With<Hero>,
        >,
        MessageWriter<'static, T>,
        Commands<'static, 'static>,
        Res<'static, FlowId>,
    );
    fn execute(
        &self,
        msg: &M,
        (hero, mut writer, mut commands, request): bevy::ecs::system::SystemParamItem<Self::Params>,
    ) -> Result {
        let (id, mut control, owner) = hero.into_inner();
        if let Some(mut owner) = owner {
            if *control == HeroControl::Story
                && self
                    .1
                    .is_some_and(|accept| owner.sole().is_some_and(|active| accept(&active)))
            {
                owner.join(FlowId::of(writer.write(T::from(msg.source()))));
            } else {
                tracing::error!(hero=?id,holder=%*owner,request=%*request,target=std::any::type_name::<T>(),"勇士已被其他流程接管，无法进入剧情");
            }
            return Ok(());
        }
        if !matches!(*control, HeroControl::Free | HeroControl::Interacting) {
            tracing::error!(hero=?id,holder=?*control,request=%*request,"勇士当前无法进入剧情");
            return Ok(());
        }
        if std::any::TypeId::of::<M>() == std::any::TypeId::of::<mota_interaction::Interact>() {
            commands.trigger(mota_interaction::InteractionOutcome::Story(msg.source()));
        }
        let instance = FlowId::of(writer.write(T::from(msg.source())));
        *control = HeroControl::Story;
        commands
            .entity(id)
            .insert(ControlOwner::new(instance))
            .remove::<(
                mota_movement::DirectionKeys,
                mota_interaction::StepInteractions,
            )>();
        Ok(())
    }
    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<T>(None)]
    }
}

#[derive(Action)]
#[viewer("结束本段剧情")]
pub(super) struct EndStory;
impl<M: Sourced> Action<M> for EndStory {
    type Params = (
        Single<
            'static,
            'static,
            (
                Entity,
                &'static mut HeroControl,
                Option<&'static mut ControlOwner>,
            ),
            With<Hero>,
        >,
        Res<'static, FlowId>,
        ResMut<'static, mota_dialogue::DialogueQueue>,
        Commands<'static, 'static>,
    );
    fn execute(
        &self,
        _: &M,
        (hero, run, mut queue, mut commands): bevy::ecs::system::SystemParamItem<Self::Params>,
    ) -> Result {
        let (id, mut control, owner) = hero.into_inner();
        queue.finish(*run);
        if let Some(mut owner) = owner
            && owner.release(*run)
        {
            commands.entity(id).remove::<ControlOwner>();
            if *control == HeroControl::Story {
                *control = HeroControl::Free;
            }
        }
        Ok(())
    }
}

/// 让带有指定地图标记的角色加入，随后可在角色窗口选择。
#[derive(Action)]
#[viewer("让{0}加入队伍")]
pub struct Join<T: mota_event::EventTarget>(pub T);

impl<M: mota_event::GameEvent, T: mota_event::EventTarget> Action<M> for Join<T> {
    type Params = (
        Single<'static, 'static, Entity, (With<T>, With<mota_characters::CharacterDefinition>)>,
        Commands<'static, 'static>,
    );

    fn execute(
        &self,
        _: &M,
        (character, mut commands): bevy::ecs::system::SystemParamItem<Self::Params>,
    ) -> Result {
        commands.entity(*character).insert(mota_characters::Joined);
        Ok(())
    }

    fn targets(&self) -> Vec<mota_event::Target> {
        vec![mota_event::Target::one::<T>().requiring::<mota_characters::CharacterDefinition>()]
    }
}
