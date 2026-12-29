use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_event::{Action, EventTarget, Target};
use mota_interaction::Interact;

/// 换层事件确定的落脚目标。
#[derive(Reflect, Clone, Copy, Debug)]
pub enum TravelTarget {
    /// 楼梯等对象所在的方格。
    Object(Entity),
    /// 楼层传送器在目标地图上的固定落脚点。
    Floor(Entity),
}

/// 等待场景切换系统处理的落脚目标。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct PendingTravel(pub Option<TravelTarget>);

/// 前往指定目标。
#[derive(Action)]
#[viewer("前往{0}")]
pub struct Travel<T: EventTarget>(pub T);
impl<T: EventTarget> Action<Interact> for Travel<T> {
    type Params = (
        Query<'static, 'static, Entity, With<T>>,
        ResMut<'static, PendingTravel>,
        Single<'static, 'static, &'static mut HeroControl, With<Hero>>,
    );
    fn execute(
        &self,
        _: &Interact,
        (targets, mut pending, hero): SystemParamItem<Self::Params>,
    ) -> Result {
        let target = targets
            .single()
            .map_err(|_| format!("找不到唯一的传送目标「{}」", self.0))?;
        pending.0 = Some(TravelTarget::Object(target));
        let mut control = hero.into_inner();
        *control = HeroControl::Travel;
        Ok(())
    }
    fn targets(&self) -> Vec<Target> {
        vec![Target::one::<T>()]
    }
}
