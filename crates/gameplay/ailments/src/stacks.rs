use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_characters::Hero;
use mota_event::{Action, Describe, GameEvent};
use std::num::NonZeroU32;

/// 勇士中毒时持有的层数。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Poison(pub NonZeroU32);

/// 勇士衰弱时持有的层数。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Weakness(pub NonZeroU32);

/// 将指定异常状态设为结算后的层数，传入零时解除。
pub struct SetStacks<T>(Option<T>);

impl SetStacks<Poison> {
    /// 设置中毒层数。
    pub fn poison(stacks: u32) -> Self {
        Self(NonZeroU32::new(stacks).map(Poison))
    }
}

impl SetStacks<Weakness> {
    /// 设置衰弱层数。
    pub fn weakness(stacks: u32) -> Self {
        Self(NonZeroU32::new(stacks).map(Weakness))
    }
}

impl Describe for SetStacks<Poison> {
    fn describe(&self) -> String {
        match self.0 {
            Some(Poison(n)) => format!("将勇士的中毒层数设为 {n} 层"),
            None => "解除勇士的中毒状态".into(),
        }
    }
}

impl Describe for SetStacks<Weakness> {
    fn describe(&self) -> String {
        match self.0 {
            Some(Weakness(n)) => format!("将勇士的衰弱层数设为 {n} 层"),
            None => "解除勇士的衰弱状态".into(),
        }
    }
}

impl<M: GameEvent, T: Component + Copy> Action<M> for SetStacks<T>
where
    Self: Describe,
{
    type Params = (
        Commands<'static, 'static>,
        Single<'static, 'static, Entity, With<Hero>>,
    );

    fn execute(&self, _: &M, (mut commands, hero): SystemParamItem<Self::Params>) -> Result {
        let mut hero = commands.entity(*hero);
        match self.0 {
            Some(effect) => hero.insert(effect),
            None => hero.remove::<T>(),
        };
        Ok(())
    }
}
