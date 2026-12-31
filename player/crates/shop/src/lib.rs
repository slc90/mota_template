//! 金币商店和物品商店。

mod merchant;

mod plugin;
mod shop;
pub use plugin::ShopPlugin;

mod input;
pub use input::install_input;
