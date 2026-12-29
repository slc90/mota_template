//! 本塔的普通战斗规则。

mod ordinary;

pub use ordinary::{Combatant, Forecast, Loss, Outcome, estimate_loss, forecast, resolve};
