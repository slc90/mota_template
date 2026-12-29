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

role!(SealGuardian, "封印守卫");
role!(DragonSealDoor, "红龙封印之门");
role!(CentralGate, "主塔中央门");
role!(SwordAltar, "走廊祭坛");
role!(VaultDoor, "宝库联动门");
role!(TowerExit, "一楼楼梯");
role!(TowerEntry, "二楼入口");
role!(PassageExit, "地下通道入口");
role!(PassageEntry, "地下一层入口");
role!(VaultExit, "宝库通道");
role!(VaultEntry, "宝库入口");
