//! 这座魔塔的具体内容和特有行为。

pub use mota_project_battle as battle;
pub use mota_project_database::Passage;
pub use mota_project_database::atlases::{ATLASES, ProjectAtlasPlugin};
pub use mota_project_database::attributes;
pub use mota_project_database::characters::{Facing, Hero, StepDuration};
pub use mota_project_database::database;
pub use mota_project_database::monsters::{Monster, MonsterInfo, Reward, SpecialAttribute};
pub use mota_project_database::shops::{GOLD_SHOP, GoldShop};
pub use mota_project_events as game;
pub use mota_project_events::{events, install_events};
pub use mota_project_images::ProjectImagePlugin;
pub use mota_project_images::items::{TELEPORTER, YELLOW_KEY};
pub use mota_project_maps::{Destination, START_MAP, Tower, maps};
pub use mota_project_music::music;
pub use mota_project_sounds::sounds;
