//! Viewer 和 Player 共用的本机配置文件读写与 BRP 端口校验。

mod file;
mod validation;

pub use file::load_for_executable;
pub use validation::{validate_brp_ports, validate_scale_factor};
