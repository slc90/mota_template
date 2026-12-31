//! 楼梯、楼层传送和落脚规则。

mod teleport;
pub use teleport::*;

mod travel;
pub use travel::*;

mod arrival;
mod placement;
pub use arrival::*;
pub use placement::{
    MapEntered, MapFocused, PrepareTravel, adjacent_landing, focus_map, place_hero,
};
