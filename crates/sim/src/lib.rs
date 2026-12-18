//! Headless deterministic object simulation shared by play, history and search.
#![forbid(unsafe_code)]
mod space;
pub use mota_grid::{Access, Grid};
pub use space::*;
mod check;
mod turn;
pub use turn::*;
pub mod chronicle;
mod conditions;
pub mod devices;
pub mod force;
pub mod motion;
pub mod senses;
pub use conditions::{CONTRACTS, Condition, Signal};
