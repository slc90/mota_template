use crate::TerrainDefinition;
use bevy::prelude::*;
use mota_appearance::RenderOrder;
use mota_image::terrains::*;
use mota_object::{DatabaseObject, Passage};

/// 按可以清除障碍的方式分类。
#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub enum Obstacle {
    /// 破墙镐和地震卷轴。
    Stone,
    /// 破冰镐。
    Ice,
    /// 冰冻徽章。
    Lava,
    /// 随意门。
    Convertible,
}

macro_rules! obstacle {
    ($ty:ident,$image:ident,$kind:ident,$name:literal) => {
        #[doc = $name]
        #[derive(Component, Default, Clone, Copy)]
        #[require(Passage = Passage::Blocked, Obstacle = Obstacle::$kind)]
        pub struct $ty;

        impl DatabaseObject for $ty {
            type Definition = TerrainDefinition;
            const DEFINITION: TerrainDefinition =
                TerrainDefinition::Static($image, RenderOrder::Normal(0));
        }
    };
}

obstacle!(Wall, WALL, Stone, "石墙");
obstacle!(DarkWall, DARK_WALL, Stone, "暗墙");
obstacle!(IceWall, ICE_WALL, Ice, "冰墙");
obstacle!(DarkIce, DARK_ICE, Ice, "暗冰");
obstacle!(Lava, LAVA, Lava, "熔岩");
obstacle!(DarkLava, DARK_LAVA, Lava, "暗熔");
obstacle!(PortalWall, PORTAL_WALL, Convertible, "随意门专用墙");
obstacle!(Net, NET, Convertible, "网");
obstacle!(BlueDoor, BLUE_DOOR, Convertible, "蓝门");
obstacle!(RedDoor, RED_DOOR, Convertible, "红门");
obstacle!(GreenDoor, GREEN_DOOR, Convertible, "绿门");
obstacle!(IronDoor, IRON_DOOR, Convertible, "铁门");
