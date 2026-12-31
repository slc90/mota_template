//! Player 的界面切换与退出。

mod plugin;
mod records;
mod screen;

pub use records::{Prompt, RecordMode, Records, SlotState};

pub use plugin::LifecyclePlugin;
pub use screen::{
    BookSelection, BookTab, EquipmentSelection, GameMenuChoice, Headless, ItemFocus, ItemSelection,
    MapActivity, Screen, Setting, StartGame, TitleChoice,
};
