//! 打开楼层并在换层时保留本局勇士。

mod scene;
mod travel;

pub use scene::{open_start, place_hero};
pub use travel::{travel, travel_pending};
