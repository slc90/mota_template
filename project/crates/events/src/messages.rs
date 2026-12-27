use bevy::prelude::*;
use mota_event::GameEvent;
use mota_map_index::InstanceHandle;

/// 当前事件的来源对象。勇士属性由本局唯一的冒险状态保存。
pub trait Sourced: GameEvent {
    /// 触发此消息的动作，供来源条件描述使用。
    const VERB: &'static str = "来源为";
    /// 返回场景销毁后仍可查询的来源。
    fn source(&self) -> InstanceHandle;
}

macro_rules! message {
    ($ty:ident, $doc:literal $(,$title:literal)? $(; $verb:literal)?) => {
        #[doc=$doc]
        #[derive(Clone,Copy,Message,GameEvent)]
        $(#[viewer($title)])?
        pub struct $ty(pub InstanceHandle);
        impl Sourced for $ty{
            $(const VERB: &'static str = $verb;)?
            fn source(&self)->InstanceHandle {self.0}
        }
        impl From<InstanceHandle> for $ty{
            fn from(value:InstanceHandle)->Self{Self(value)}
        }
    };
}
message!(MonsterDefeated, "战斗结束，来源为被击败的怪物。"; "击败");
message!(Interact, "勇士与一个具体地图对象交互。"; "接触");
message!(DoorOpened, "门由关闭变为打开。"; "打开");
message!(
    DragonSealReleased,
    "红龙倒下时勇士携带宝剑。",
    "红龙封印解除"
);
message!(SwordFound, "勇士踏入走廊祭坛。", "祭坛上的宝剑");
message!(GateWarning, "主塔中央门打开。", "守卫的警告");
message!(SealEcho, "二楼的封印门打开。", "封印门的回响");
message!(VaultReleased, "地下封印解除。", "开启宝库");
