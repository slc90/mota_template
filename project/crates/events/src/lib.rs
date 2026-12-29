//! 本塔的常规交互、机关和剧情。查看器只读取 events()。

mod actions;
mod ailments;
mod catalog;
mod checks;
mod messages;
mod shop;
mod state;
mod teleport;
pub use teleport::{Destinations, Teleport, Visited};

pub use actions::SetMenuAccess;
pub use ailments::{Poison, SetStacks, Weakness};
pub use catalog::{events, install_events};
pub use messages::*;
pub use shop::{ShopPurchases, ShopVisit};
pub use state::{
    DialogueQueue, DirectionKeys, HeroControl, Inventory, MenuAccess, PendingTravel, Possession,
    StepInteractions, StepTarget, TravelTarget, begin_game,
};
