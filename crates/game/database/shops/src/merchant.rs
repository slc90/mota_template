use bevy::prelude::*;
use mota_animation::Source;
use mota_appearance::{Appearance, RenderOrder, SpriteSize};
use mota_atlas::{AtlasFrame, MERCHANT_ATLAS};
use mota_items::*;
use mota_object::{DatabaseObject, InteractiveLayer, ObjectDefinition};

/// 同一物品的买卖价格，以玩家为准。缺少某个价格表示不提供该方向的交易。
pub struct Goods {
    /// 与地图拾取共用的物品定义。
    pub item: ItemDefinition,
    /// 玩家买入一件所需金币。
    pub buy: Option<u32>,
    /// 玩家卖出一件所得金币。
    pub sell: Option<u32>,
}

impl Goods {
    /// 直接引用道具类型填写商人的价目表。
    pub const fn new<T: DatabaseObject<Definition = ItemDefinition>>(
        buy: Option<u32>,
        sell: Option<u32>,
    ) -> Self {
        Self {
            item: T::DEFINITION,
            buy,
            sell,
        }
    }
}

/// 一家物品商店的外观与价目表。
#[derive(Component, Clone, Copy)]
pub struct Merchant {
    /// 店名。
    pub name: &'static str,
    /// 地图与店内显示的商人。
    pub appearance: AtlasFrame,
    /// 按排列顺序展示商品。
    pub goods: &'static [Goods],
}

impl ObjectDefinition for Merchant {
    fn scene(self) -> impl Scene {
        let Self {
            name, appearance, ..
        } = self;
        bsn! {
            Name(name) InteractiveLayer RenderOrder::Normal(10)
            template(move |_| Ok(self))
            template(move |_| Ok(Appearance(Source::Atlas(appearance))))
            template(move |_| Ok(SpriteSize(Vec2::splat(64.))))
        }
    }
}

/// 主塔的红衣商人。
#[derive(Component, Default)]
#[require(mota_object::Passage = mota_object::Passage::OnBump)]
pub struct RedMerchant;

impl DatabaseObject for RedMerchant {
    type Definition = Merchant;
    const DEFINITION: Merchant = Merchant {
        name: "物品商店",
        appearance: MERCHANT_ATLAS.frame(4),
        goods: &[
            Goods::new::<YellowKey>(Some(10), Some(5)),
            Goods::new::<Antidote>(Some(15), Some(7)),
            Goods::new::<Pickaxe>(Some(25), Some(12)),
            Goods::new::<IronSword>(Some(40), Some(20)),
            Goods::new::<IronShield>(Some(60), Some(30)),
            Goods::new::<RedPotion>(Some(10), None),
            Goods::new::<BlueGem>(Some(20), None),
            Goods::new::<LuckyCoin>(Some(30), Some(15)),
            Goods::new::<Bomb>(None, Some(10)),
        ],
    };
}
