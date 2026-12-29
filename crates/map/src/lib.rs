//! 魔塔地图的尺寸、方格坐标、对象占用范围和查看图层组件。

mod catalog;
mod layout;
mod map_types;
mod placement;

pub use catalog::{MapDefinition, MapGroup};
#[doc(hidden)]
pub use layout::{Layout, positions};
pub use map_types::*;
pub use placement::{DatabaseType, PlacementMarker};
#[doc(hidden)]
pub use placement::{marker, marker_value, object};
