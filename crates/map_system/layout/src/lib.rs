//! 魔塔地图的布局和对象放置。

mod catalog;
mod layout;

mod placement;

pub use catalog::{MapDefinition, MapGroup};
#[doc(hidden)]
pub use layout::{Layout, positions};

pub use placement::{DatabaseType, MonsterDrop, drops};
#[doc(hidden)]
pub use placement::{marker, marker_value, object};
