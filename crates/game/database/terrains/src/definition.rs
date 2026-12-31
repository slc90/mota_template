//! 地面、墙壁、门、楼梯和独立触发位置。
use bevy::prelude::*;
use mota_animation::Source;
use mota_appearance::{Appearance, RenderOrder};
use mota_image::ImageInfo;
use mota_image::terrains::*;
use mota_object::EventLayer;
use mota_object::InteractiveLayer;
use mota_object::StaticLayer;
use mota_object::{DatabaseObject, ObjectDefinition};

/// 地形的外观和常规图层。
pub enum TerrainDefinition {
    /// 静态场景。
    Static(ImageInfo, RenderOrder),
    /// 可交互的场景。
    Interactive(ImageInfo, RenderOrder),
    /// 机关及初始状态。
    Device(crate::Mechanism, bool),
    /// 没有图片的独立触发点。
    Trigger,
}

impl TerrainDefinition {
    /// 地形使用的原图。
    pub fn image(&self) -> Option<ImageInfo> {
        match *self {
            Self::Static(image, _) | Self::Interactive(image, _) => Some(image),
            Self::Device(kind, active) => Some(kind.image(active)),
            Self::Trigger => None,
        }
    }

    /// 数据库名称。
    pub fn name(&self) -> &'static str {
        match self {
            Self::Device(crate::Mechanism::Gate, _) => "闸门",
            Self::Device(crate::Mechanism::Switch, _) => "开关",
            _ => self.image().map_or("剧情触发点", |i| i.name),
        }
    }
}

impl ObjectDefinition for TerrainDefinition {
    fn scene(self) -> impl Scene {
        let name = self.name();
        let device = if let Self::Device(kind, active) = self {
            Some(bsn! { template(move |_| Ok(kind)) template(move |_| Ok(crate::Active(active))) })
        } else {
            None
        };
        let appearance = self.image().filter(|_| device.is_none()).map(|image| {
            bsn! {
                template(move |_| Ok(Appearance(Source::Image(image))))
            }
        });
        let order = match self {
            Self::Static(_, order) | Self::Interactive(_, order) => order,
            Self::Device(kind, _) => kind.order(),
            Self::Trigger => RenderOrder::default(),
        };
        let background = matches!(self, Self::Static(..)).then(|| bsn! {StaticLayer});
        let action = matches!(self, Self::Interactive(..) | Self::Device(..))
            .then(|| bsn! {InteractiveLayer});
        let trigger = matches!(self, Self::Trigger).then(|| bsn! {EventLayer});
        bsn! { Name(name) @{background} @{action} @{trigger} template(move |_|Ok(order)) @{appearance} @{device} }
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

/// 上楼梯。
#[derive(Component, Default, Clone, Copy)]
#[require(mota_object::Passage = mota_object::Passage::OnEnter)]
pub struct Stairs;

impl DatabaseObject for Stairs {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition =
        TerrainDefinition::Interactive(STAIRS, RenderOrder::Normal(0));
}

/// 黄门。
#[derive(Component, Default, Clone, Copy)]
#[require(mota_object::Passage = mota_object::Passage::OnBump)]
pub struct YellowDoor;

impl DatabaseObject for YellowDoor {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition =
        TerrainDefinition::Interactive(YELLOW_DOOR, RenderOrder::Normal(10));
}

/// 剧情触发点。
#[derive(Component, Default, Clone, Copy)]
#[require(mota_object::Passage = mota_object::Passage::OnEnter)]
pub struct StoryTrigger;

impl DatabaseObject for StoryTrigger {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition = TerrainDefinition::Trigger;
}

impl YellowDoor {
    /// 保留原对象的位置和机关标记，将障碍改为可用黄钥匙开启的门。
    pub fn convert(mut entity: EntityWorldMut) {
        entity.remove::<(crate::Obstacle, StaticLayer, mota_object::Passage)>();
        mota_object::DatabaseType::replace::<Self>(&mut entity);
        entity.insert((
            Name::new(YELLOW_DOOR.name),
            InteractiveLayer,
            RenderOrder::Normal(10),
            Appearance(Source::Image(YELLOW_DOOR)),
        ));
    }
}
