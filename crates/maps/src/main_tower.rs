pub(crate) mod first_floor;
mod second_floor;

use mota_map::MapGroup;

pub(super) fn group() -> MapGroup {
    MapGroup {
        name: "主塔",
        entries: vec![(&first_floor::MAP).into(), (&second_floor::MAP).into()],
    }
}
