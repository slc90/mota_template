//! 地图实例参与机关和楼层连接的角色。
use bevy::prelude::*;
use mota_event::EventTarget;

macro_rules! role {
    ($name:ident, $label:literal) => {
        #[doc = $label]
        #[derive(Component, Clone, Default, EventTarget)]
        #[viewer($label)]
        pub struct $name;
        impl mota_object::PlacementMarker for $name {}
    };
}

/// 允许作为开门行为目标的地图角色。
pub trait DoorTarget: EventTarget {}

role!(SealGuardian, "封印守卫");
role!(DragonSealDoor, "红龙封印之门");
role!(CentralGate, "主塔中央门");
role!(WestPlate, "一楼西侧踏板");
role!(WestGate, "西侧闸门");
role!(SpikeSwitch, "一楼东侧开关");
role!(HallSpikes, "一楼与二楼的走廊地刺");
role!(SwordAltar, "西侧祭坛");
role!(GateWarden, "一楼守卫");
role!(VaultDoor, "宝库联动门");
impl DoorTarget for DragonSealDoor {}
impl DoorTarget for VaultDoor {}

role!(TowerExit, "一楼楼梯");
role!(TowerEntry, "二楼入口");
role!(PassageExit, "地下通道入口");
role!(PassageEntry, "地下一层入口");
role!(VaultExit, "宝库通道");
role!(VaultEntry, "宝库入口");

/// 上下楼器与楼梯共用的到达位置。
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum StairLanding {
    /// 从下一层上来。
    FromBelow,
    /// 从上一层下来。
    FromAbove,
}
impl mota_object::PlacementMarker for StairLanding {}

/// 在该楼层禁止使用上楼器和下楼器。
#[derive(Component, Default)]
pub struct NoFloorTools;
