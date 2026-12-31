use mota_event::GameEvent;
use mota_map_index::InstanceHandle;

/// 当前事件的来源对象。
pub trait Sourced: GameEvent {
    /// 返回场景销毁后仍可查询的来源。
    fn source(&self) -> InstanceHandle;
}

/// 声明带有地图来源的事件。
#[macro_export]
macro_rules! message {
    ($ty:ident, $doc:literal $(, $title:literal)?) => {
        #[doc = $doc]
        #[derive(Clone, Copy, bevy::prelude::Message, mota_event::GameEvent, bevy::prelude::Reflect)]
        $(#[viewer($title)])?
        pub struct $ty(pub $crate::InstanceHandle);

        impl $crate::Sourced for $ty {
            fn source(&self) -> $crate::InstanceHandle {
                self.0
            }
        }

        impl mota_event::SaveEvent for $ty {
            type Data = $crate::InstanceHandle;

            fn save(&self, _: &bevy::prelude::World) -> bevy::prelude::Result<Self::Data> {
                Ok(self.0)
            }
            fn load(data: Self::Data, _: &[bevy::prelude::Entity]) -> bevy::prelude::Result<Self> {
                Ok(Self(data))
            }
        }

        impl From<$crate::InstanceHandle> for $ty {
            fn from(value: $crate::InstanceHandle) -> Self {
                Self(value)
            }
        }
    };
}

message!(Interact, "勇士与一个具体地图对象交互。");

/// 勇士直接交互的结算结果。机关联动和剧情引起的变化归入原交互。
#[derive(bevy::prelude::Event, Clone, Copy, Debug)]
pub enum InteractionOutcome {
    /// 已结算战斗，包括勇士战败。
    Battle(InstanceHandle),
    /// 落脚时触发怪物攻击或地刺。
    Hazard(InstanceHandle),
    /// 踏板或开关已改变状态。
    Mechanism(InstanceHandle),
    /// 已拾取道具。
    Pickup(InstanceHandle),
    /// 已用钥匙开门。
    Unlock(InstanceHandle),
    /// 直接触发剧情的交互。
    Story(InstanceHandle),
    /// 已完成交易。
    Purchase(InstanceHandle),
}
