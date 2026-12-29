//! 地图和数据库共用的动画定义，播放进度由实例另行保存。

mod definition;
mod playback;

pub use definition::{Animation, Frame, Frames, Layer, Repeat, Source};
pub use playback::Playback;

mod monsters;
pub use monsters::*;

mod effects;
pub use effects::*;

mod characters;
pub use characters::*;
