//! 金币商店的外观、价格和可购买的属性。
use bevy::prelude::*;
use mota_animation::Source;
use mota_appearance::{Appearance, RenderOrder, SpriteSize};
use mota_atlas::AtlasFrame;
use mota_atlas::STATUE_ATLAS;
use mota_object::InteractiveLayer;
use mota_object::{DatabaseObject, ObjectDefinition};
use std::fmt;

/// 一次购买提升的属性及增量。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
pub enum Upgrade {
    /// 增加攻击。
    Attack(u32),
    /// 增加防御。
    Defense(u32),
    /// 增加生命。
    Health(u32),
}

impl fmt::Display for Upgrade {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Attack(n) => write!(f, "攻击 +{n}"),
            Self::Defense(n) => write!(f, "防御 +{n}"),
            Self::Health(n) => write!(f, "生命 +{n}"),
        }
    }
}

/// 本塔各层共用的金币商店。
#[derive(Component, Default, Reflect)]
#[reflect(Component)]
#[require(mota_object::Passage = mota_object::Passage::OnBump)]
pub struct GoldShop;

/// 全塔金币商店共用的购买选项和定价。
pub const GOLD_SHOP: ShopDefinition = GoldShop::DEFINITION;

/// 地图、商店界面和数据库目录共用的定义。
pub struct ShopDefinition {
    /// 商店名称。
    pub name: &'static str,
    /// 默认外观。
    pub appearance: AtlasFrame,
    /// 本局第一次购买的价格。
    pub first_price: u32,
    /// 每购买一次增加的价格。
    pub price_step: u32,
    /// 按显示顺序排列的选项。
    pub offers: [Upgrade; 3],
}

impl DatabaseObject for GoldShop {
    type Definition = ShopDefinition;
    const DEFINITION: ShopDefinition = ShopDefinition {
        name: "金币商店",
        appearance: STATUE_ATLAS.frame(8),
        first_price: 1,
        price_step: 1,
        offers: [
            Upgrade::Attack(2),
            Upgrade::Defense(4),
            Upgrade::Health(400),
        ],
    };
}

impl ObjectDefinition for ShopDefinition {
    fn scene(self) -> impl Scene {
        let Self {
            name, appearance, ..
        } = self;
        bsn! {
            Name(name) InteractiveLayer RenderOrder::Normal(10)
            template(move |_| Ok(Appearance(Source::Atlas(appearance))))
            template(move |_| Ok(SpriteSize(Vec2::splat(64.))))
        }
    }
}
