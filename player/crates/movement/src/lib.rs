//! 勇士的地图操作和行走表现。
mod display;
mod movement;
mod walk;
pub use movement::{FinishMovement, HandleMovement, MoveInput, MovementPlugin, route};
pub use walk::WalkStep;
