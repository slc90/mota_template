//! 角色对象。
use bevy::prelude::*;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_image::ImageInfo;
use mota_map::InteractiveLayer;
use mota_map_render::RenderOrder;
use mota_project_images::characters::HERO;

/// 开局时移交给本局状态的勇士属性。
#[derive(Component, Clone, Copy, mota_details::ViewerDetails)]
pub struct InitialStats {
    /// 初始生命。
    #[viewer("生命")]
    pub health: u32,
    /// 初始防御。
    #[viewer("防御")]
    pub defense: u32,
    /// 初始经验。
    #[viewer("经验")]
    pub experience: u32,
    /// 初始金币。
    #[viewer("金币")]
    pub gold: u32,
}

/// 角色在地图上的朝向。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub enum Facing {
    /// 朝下。
    #[default]
    Down,
    /// 朝左。
    Left,
    /// 朝上。
    Up,
    /// 朝右。
    Right,
}
impl mota_map::PlacementMarker for Facing {}

/// 角色的初始外观和属性。
pub struct CharacterDefinition {
    pub(crate) image: ImageInfo,
    pub(crate) stats: InitialStats,
}

impl ObjectDefinition for CharacterDefinition {
    fn scene(self) -> impl Scene {
        let Self { image, stats } = self;
        bsn! {Name({image.name}) InteractiveLayer RenderOrder::Normal(30) template(move |_| Ok(stats)) @{image}}
    }
}

/// 勇士。
#[derive(Component, Default, Clone, Copy)]
pub struct Hero;

impl DatabaseObject for Hero {
    type Definition = CharacterDefinition;
    const DEFINITION: CharacterDefinition = CharacterDefinition {
        image: HERO,
        stats: InitialStats {
            health: 100,
            defense: 0,
            experience: 0,
            gold: 0,
        },
    };
}
