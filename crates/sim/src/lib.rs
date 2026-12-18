//! Headless deterministic object simulation shared by play, history and search.
#![forbid(unsafe_code)]
mod space;
pub use space::*;
pub use mota_grid::{Grid,Access};
