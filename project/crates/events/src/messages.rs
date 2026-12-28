use bevy::prelude::*;
use mota_event::GameEvent;
use mota_map_index::InstanceHandle;

/// 当前事件的来源对象。
pub trait Sourced: GameEvent {
    /// 返回场景销毁后仍可查询的来源。
    fn source(&self) -> InstanceHandle;
}

macro_rules! message {
    ($ty:ident, $doc:literal $(,$title:literal)?) => {
        #[doc=$doc]
        #[derive(Clone,Copy,Message,GameEvent,Reflect)]
        $(#[viewer($title)])?
        pub struct $ty(pub InstanceHandle);
        impl Sourced for $ty{
            fn source(&self)->InstanceHandle {self.0}
        }
        impl From<InstanceHandle> for $ty{
            fn from(value:InstanceHandle)->Self{Self(value)}
        }
    };
}
message!(MonsterDefeated, "战斗结束，来源为被击败的怪物。");
message!(Interact, "勇士与一个具体地图对象交互。");
message!(DoorOpened, "门由关闭变为打开。");
message!(
    DragonSealReleased,
    "红龙倒下时勇士携带宝剑。",
    "红龙封印解除"
);
message!(SwordFound, "勇士踏入走廊祭坛。", "祭坛上的宝剑");
message!(GateWarning, "主塔中央门打开。", "守卫的警告");
message!(SealEcho, "二楼的封印门打开。", "封印门的回响");
message!(VaultReleased, "地下封印解除。", "开启宝库");

/// 向战斗系统请求与当前接触的怪物交战，消息本身不改变胜负。
#[derive(Message, Clone, Copy, Reflect)]
pub struct BattleRequested(pub InstanceHandle);
