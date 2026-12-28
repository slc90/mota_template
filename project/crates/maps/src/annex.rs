mod courtyard;
mod library;

use mota_map::MapGroup;

pub(super) fn group() -> MapGroup {
    MapGroup {
        name: "别馆",
        entries: vec![(&courtyard::MAP).into(), (&library::MAP).into()],
    }
}
