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
