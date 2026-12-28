mod treasury;

use mota_map::MapGroup;

pub(super) fn group() -> MapGroup {
    MapGroup {
        name: "密室",
        entries: vec![(&treasury::MAP).into()],
    }
}
