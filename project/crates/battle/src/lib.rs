//! 本塔的普通战斗规则。

mod ordinary;

pub use ordinary::{Combatant, Loss, Outcome, estimate_loss, resolve};
