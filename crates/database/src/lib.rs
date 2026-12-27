//! 让地图和查看器共用对象类型、初始定义与浏览目录。

mod catalog;
mod object;

pub use catalog::{Category, Database, Detail, Entry, Section};
pub use object::{DatabaseObject, ObjectDefinition};
