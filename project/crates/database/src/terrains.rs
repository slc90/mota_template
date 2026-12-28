//! 地面、墙壁、门、楼梯和独立触发位置。
use bevy::prelude::*;
use mota_animation::Source;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_image::ImageInfo;
use mota_map::{EventLayer, InteractiveLayer, StaticLayer};
use mota_map_render::{Appearance, RenderOrder};
use mota_project_images::terrains::*;

/// 地形的外观和常规图层。
pub enum TerrainDefinition {
    /// 静态场景。
    Static(ImageInfo, RenderOrder),
    /// 可交互的场景。
    Interactive(ImageInfo, RenderOrder),
    /// 没有图片的独立触发点。
    Trigger,
}

impl TerrainDefinition {
    pub(crate) fn image(&self) -> Option<ImageInfo> {
        match *self {
            Self::Static(image, _) | Self::Interactive(image, _) => Some(image),
            Self::Trigger => None,
        }
    }

    pub(crate) fn name(&self) -> &'static str {
        self.image().map_or("剧情触发点", |i| i.name)
    }
}

impl ObjectDefinition for TerrainDefinition {
    fn scene(self) -> impl Scene {
        let name = self.name();
        let appearance = self.image().map(|image| {
            bsn! {
                template(move |_| Ok(Appearance(Source::Image(image))))
            }
        });
        let order = match self {
            Self::Static(_, order) | Self::Interactive(_, order) => order,
            Self::Trigger => RenderOrder::default(),
        };
        let background = matches!(self, Self::Static(..)).then(|| bsn! {StaticLayer});
        let action = matches!(self, Self::Interactive(..)).then(|| bsn! {InteractiveLayer});
        let trigger = matches!(self, Self::Trigger).then(|| bsn! {EventLayer});
        bsn! { Name(name) @{background} @{action} @{trigger} template(move |_|Ok(order)) @{appearance} }
    }
}

/// 石板地面。
#[derive(Component, Default, Clone, Copy)]
pub struct Floor;

impl DatabaseObject for Floor {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition =
        TerrainDefinition::Static(FLOOR, RenderOrder::Background(0));
}

/// 石墙。
#[derive(Component, Default, Clone, Copy)]
#[require(crate::Passage = crate::Passage::Blocked)]
pub struct Wall;

impl DatabaseObject for Wall {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition = TerrainDefinition::Static(WALL, RenderOrder::Normal(0));
}

/// 上楼梯。
#[derive(Component, Default, Clone, Copy)]
#[require(crate::Passage = crate::Passage::OnEnter)]
pub struct Stairs;

impl DatabaseObject for Stairs {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition =
        TerrainDefinition::Interactive(STAIRS, RenderOrder::Normal(0));
}

/// 黄门。
#[derive(Component, Default, Clone, Copy)]
#[require(crate::Passage = crate::Passage::OnBump)]
pub struct YellowDoor;

impl DatabaseObject for YellowDoor {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition =
        TerrainDefinition::Interactive(YELLOW_DOOR, RenderOrder::Normal(10));
}

/// 剧情触发点。
#[derive(Component, Default, Clone, Copy)]
#[require(crate::Passage = crate::Passage::OnEnter)]
pub struct StoryTrigger;

impl DatabaseObject for StoryTrigger {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition = TerrainDefinition::Trigger;
}
