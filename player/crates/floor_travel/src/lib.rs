//! 楼层传送器的键盘导航、楼层列表和只读地图预览。

mod navigation;
mod preview;
mod view;

pub use navigation::FloorTravel;
pub use preview::sync_preview;
pub use view::FloorTravelPlugin;

mod input;
pub use input::install_input;
