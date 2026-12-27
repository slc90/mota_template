//! 角色对象。
use bevy::prelude::*;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_image::ImageInfo;
use mota_map::InteractiveLayer;
use mota_map_render::RenderOrder;
use mota_project_images::characters::HERO;

/// 角色的初始外观。
pub struct CharacterDefinition(pub(crate) ImageInfo);

impl ObjectDefinition for CharacterDefinition {
    fn scene(self) -> impl Scene {
        let image = self.0;
        bsn! {Name({image.name}) InteractiveLayer RenderOrder::Normal(30) @{image}}
    }
}

/// 勇士。
#[derive(Component, Default, Clone, Copy)]
pub struct Hero;

impl DatabaseObject for Hero {
    type Definition = CharacterDefinition;
    const DEFINITION: CharacterDefinition = CharacterDefinition(HERO);
}
