use bevy::prelude::*;
use mota_grid::GridPosition;

/// 楼传中可切换的塔，顺序与地图浏览目录无关。
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Reflect)]
pub enum Tower {
    /// 主塔各层。
    Main,
    /// 地下通道和宝库。
    Underground,
    /// 庭院和藏书室。
    Annex,
}

impl Tower {
    /// 楼层列表上方的塔名。
    pub fn name(self) -> &'static str {
        match self {
            Self::Main => "主塔",
            Self::Underground => "地下区域",
            Self::Annex => "别馆",
        }
    }
}

/// 地图根实体上的楼传定义。
#[derive(Component, Clone, Reflect)]
#[reflect(Component)]
pub struct Destination {
    /// 所属的传送分区。
    pub tower: Tower,
    /// 本塔内的列表顺序。
    pub order: u32,
    /// 从任何楼层传来时的落脚方格。
    pub landing: GridPosition,
}

pub(crate) fn destination(tower: Tower, order: u32, x: u32, y: u32) -> impl Scene {
    template(move |_| {
        Ok(Destination {
            tower,
            order,
            landing: GridPosition { x, y },
        })
    })
}
