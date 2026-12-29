//! 只读浏览工程提供的数据库分类、条目及详情。

mod animation;
mod browser;
mod details;
mod pane;
mod selection;

pub use browser::{DatabaseViewPlugin, mount};

mod catalog;
