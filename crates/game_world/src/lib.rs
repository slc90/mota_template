//! 创建和清理一局游戏中的常驻实体与资源。

mod session;
pub use session::{clear, start};
