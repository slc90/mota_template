use crate::{Interact, StepInteractions, StepTarget};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_characters::Hero;
use mota_event::Action;
use mota_map_index::{CurrentMap, InstanceHandle};

/// 交互只接受当前楼层仍然存在的对象。
#[derive(bevy::ecs::system::SystemParam)]
pub struct FloorObjects<'w, 's> {
    current: Res<'w, CurrentMap>,
    children: Query<'w, 's, &'static Children>,
    objects: Query<'w, 's, (Entity, &'static InstanceHandle)>,
}

impl FloorObjects<'_, '_> {
    /// 通过实例句柄在当前楼层查找仍然存在的对象。
    pub fn find(&self, source: InstanceHandle) -> Option<Entity> {
        let children = self.children.get(self.current.0).ok()?;
        self.objects
            .iter_many(children.iter())
            .flatten()
            .find_map(|(entity, id)| (*id == source).then_some(entity))
    }
}

/// 仅结束当前步正在等待的目标，也允许直接发起与移动无关的交互。
#[derive(Action)]
#[viewer("完成本次交互")]
pub struct FinishInteraction;
impl Action<Interact> for FinishInteraction {
    type Params = Query<'static, 'static, &'static mut StepInteractions, With<Hero>>;
    fn execute(&self, msg: &Interact, mut hero: SystemParamItem<Self::Params>) -> Result {
        if let Ok(mut step) = hero.single_mut()
            && step.current == StepTarget::Contact(msg.0)
        {
            step.current = StepTarget::Done;
        }
        Ok(())
    }
}
