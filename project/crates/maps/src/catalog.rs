use crate::{main_tower, underground};
use mota_map::MapGroup;

/// 按地图树的显示顺序组织整座塔的顶层区域。
pub fn maps() -> MapGroup {
    MapGroup {
        name: "地图",
        entries: vec![main_tower::group().into(), underground::group().into()],
    }
}
