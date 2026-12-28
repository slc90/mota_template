//! 角色对象。
use bevy::prelude::*;
use mota_database::{DatabaseObject, ObjectDefinition};
use mota_image::ImageInfo;
use mota_map::InteractiveLayer;
use mota_map_render::RenderOrder;
use mota_project_images::characters::HERO;

/// 创建勇士时从角色定义复制，游玩时由本局勇士持有。
#[derive(Component, Clone, Copy, Reflect, mota_details::ViewerDetails)]
#[reflect(Component)]
pub struct HeroAttributes {
    /// 等级。
    #[viewer("等级")]
    pub level: u32,
    /// 生命。
    #[viewer("生命")]
    pub health: u32,
    /// 攻击。
    #[viewer("攻击")]
    pub attack: u32,
    /// 防御。
    #[viewer("防御")]
    pub defense: u32,
    /// 护盾。
    #[viewer("护盾")]
    pub shield: u32,
    /// 经验。
    #[viewer("经验")]
    pub experience: u32,
    /// 金币。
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
    pub(crate) stats: HeroAttributes,
}

impl ObjectDefinition for CharacterDefinition {
    fn scene(self) -> impl Scene {
        let Self { image, stats } = self;
        bsn! {Name({image.name}) InteractiveLayer RenderOrder::Normal(30) template(move |_| Ok(stats)) @{image}}
    }
}

/// 勇士。
#[derive(Component, Default, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct Hero;

impl DatabaseObject for Hero {
    type Definition = CharacterDefinition;
    const DEFINITION: CharacterDefinition = CharacterDefinition {
        image: HERO,
        stats: HeroAttributes {
            level: 1,
            health: 100,
            attack: 10,
            defense: 0,
            shield: 0,
            experience: 0,
            gold: 0,
        },
    };
}
