mod basement;
mod secret_room;

use mota_map::MapGroup;

pub(super) fn group() -> MapGroup {
    MapGroup {
        name: "地下区域",
        entries: vec![(&basement::MAP).into(), secret_room::group().into()],
    }
}
