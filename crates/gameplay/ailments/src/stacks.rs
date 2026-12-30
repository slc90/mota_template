use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_attributes::ailments::{POISON_PERCENT, SLOW_ROUNDS, WEAKNESS_PERCENT};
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

/// 勇士迟缓时持有的层数。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Slowness(pub NonZeroU32);

/// 诅咒期间无法获得战斗奖励。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Curse;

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

impl SetStacks<Slowness> {
    /// 设置迟缓层数，传入零时解除。
    pub fn slowness(stacks: u32) -> Self {
        Self(NonZeroU32::new(stacks).map(Slowness))
    }
}

impl Describe for SetStacks<Slowness> {
    fn describe(&self) -> String {
        match self.0 {
            Some(Slowness(n)) => format!("将勇士的迟缓层数设为 {n} 层"),
            None => "解除勇士的迟缓状态".into(),
        }
    }
}

/// 解除诅咒，之后的战斗恢复发放金币和经验。
#[derive(Action)]
#[viewer("解除勇士的诅咒")]
pub struct LiftCurse;

impl<M: GameEvent> Action<M> for LiftCurse {
    type Params = (
        Commands<'static, 'static>,
        Single<'static, 'static, Entity, With<Hero>>,
    );
    fn execute(&self, _: &M, (mut commands, hero): SystemParamItem<Self::Params>) -> Result {
        commands.entity(*hero).remove::<Curse>();
        Ok(())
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

/// 按当前衰弱层数计算实际攻防，解除后仍使用原有基础值。
pub fn effective(base: u32, weakness: Option<&Weakness>) -> u32 {
    weakness.map_or(base, |layers| {
        (f64::from(base) * (f64::from(WEAKNESS_PERCENT) / 100.).powf(f64::from(layers.0.get())))
            as u32
    })
}

/// 计入中毒后的战斗伤害百分比。
pub fn damage_percent(poison: Option<&Poison>) -> u128 {
    100 + poison.map_or(0, |v| u128::from(v.0.get()) * u128::from(POISON_PERCENT))
}

/// 迟缓使怪物在勇士出手前多攻击的回合数。
pub fn extra_rounds(slow: Option<&Slowness>) -> u128 {
    slow.map_or(0, |v| u128::from(v.0.get()) * u128::from(SLOW_ROUNDS))
}
