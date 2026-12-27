//! 事件树、流程图与节点详情。
mod browser;
mod details;
mod graph;
mod sidebar;
use viewer_widgets as ui;

pub use browser::{EventViewPlugin, mount};
