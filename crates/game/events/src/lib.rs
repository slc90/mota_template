//! 常规交互、机关和剧情的流程编排。

mod actions;
mod catalog;
mod conditions;
mod mechanisms;
mod music;
mod passages;
mod seal;
pub use actions::Join;
pub use catalog::{events, install_events};

mod quest;
mod scenes;
pub use scenes::OPENING;
