use crate::{annex, main_tower, underground};
use mota_map::MapDefinition;
use mota_map::MapGroup;

/// 开始新游戏时打开的地图，与地图树中的排列顺序无关。
pub const START_MAP: &MapDefinition = &main_tower::first_floor::MAP;

/// 按地图树的显示顺序组织整座塔的顶层区域。
pub fn maps() -> MapGroup {
    MapGroup {
        name: "地图",
        entries: vec![
            main_tower::group().into(),
            underground::group().into(),
            annex::group().into(),
        ],
    }
}
