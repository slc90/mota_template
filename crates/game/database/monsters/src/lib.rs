//! 怪物对象。

pub mod special;

mod definition;
pub use definition::*;

mod roster;
pub use roster::monster_definitions;

mod slimes;
pub use slimes::*;

mod bats;
pub use bats::*;

mod dragons;
pub use dragons::*;
