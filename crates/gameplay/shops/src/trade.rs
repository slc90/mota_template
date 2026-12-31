use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_attributes::{Defense, Gold, Health};
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_event::{Action, Condition};
use mota_interaction::{FloorObjects, Interact, current_object};
use mota_inventory::Inventory;
use mota_shops::{Goods, Merchant};

/// 物品买卖方向，以玩家为准。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect, serde::Serialize, serde::Deserialize)]
pub enum Side {
    /// 从商人处买入。
    Buy,
    /// 将背包中的物品卖给商人。
    Sell,
}

/// 物品商店的交互状态。离店后不再保留选中项。
#[derive(Component, Clone, Copy, Reflect)]
#[reflect(Component)]
pub struct TradeVisit {
    /// 当前交互的商人。
    pub merchant: Entity,
    /// 当前预览的交易方向。
    pub side: Side,
    /// 在可见列表中的位置，选择交易方式时为空。
    pub selected: Option<usize>,
}

/// 可见的商品与按当前持有量计算的单件交易结果。
pub struct Quote {
    /// 商品定义。
    pub goods: &'static Goods,
    /// 立即生效的物品没有持有数量。
    pub count: Option<u32>,
    /// 这笔交易的单价。
    pub price: u32,
    /// 成交后的余额，买不起时为还差的金币数。
    pub balance: Result<u32, u32>,
    side: Side,
}

impl Side {
    /// 按商人的价目表列出当前交易方向下可见的物品。
    pub fn list(
        self,
        merchant: &Merchant,
        bag: &Inventory,
        gold: Gold,
    ) -> impl Iterator<Item = Quote> {
        merchant.goods.iter().filter_map(move |goods| {
            let count = bag.count(goods.item.effect.0);
            let (price, balance) = match self {
                Side::Buy => {
                    let price = goods.buy?;
                    (
                        price,
                        gold.0.checked_sub(price).ok_or_else(|| price - gold.0),
                    )
                }
                Side::Sell => {
                    let price = goods.sell?;
                    if count? == 0 {
                        return None;
                    }
                    (price, Ok(gold.0 + price))
                }
            };
            Some(Quote {
                goods,
                count,
                price,
                balance,
                side: self,
            })
        })
    }
}

impl Quote {
    /// 确认这笔交易，供正常游玩和录像回放共用。
    pub fn settle(
        &self,
        bag: &mut Inventory,
        gold: &mut Gold,
        health: &mut Health,
        defense: &mut Defense,
    ) -> Result {
        let balance = self.balance.map_err(|_| "购买物品的金币不足")?;
        let effect = self.goods.item.effect.0;
        match self.side {
            Side::Buy => bag.receive(effect, health, defense),
            Side::Sell => bag.take_one(effect)?,
        }
        gold.0 = balance;
        Ok(())
    }
}

/// 交互对象是当前楼层的物品商人。
pub struct AtMerchant;
impl Condition<Interact> for AtMerchant {
    fn check(&self, msg: &Interact, world: &World) -> bool {
        current_object(world, msg.0).is_some_and(|e| world.get::<Merchant>(e).is_some())
    }
}

/// 进店交互在打开面板后即结束，各笔交易独立结算。
#[derive(Action)]
#[viewer("打开物品商店，勇士可以按商人的价目表买卖物品")]
pub struct OpenMerchant;
impl Action<Interact> for OpenMerchant {
    type Params = (
        FloorObjects<'static, 'static>,
        Single<'static, 'static, (Entity, &'static mut HeroControl), With<Hero>>,
        Commands<'static, 'static>,
    );
    fn execute(
        &self,
        msg: &Interact,
        (floor, hero, mut commands): SystemParamItem<Self::Params>,
    ) -> Result {
        let merchant = floor.find(msg.0).ok_or("本层找不到商人")?;
        let (id, mut control) = hero.into_inner();
        *control = HeroControl::Shopping;
        commands.entity(id).insert(TradeVisit {
            merchant,
            side: Side::Buy,
            selected: None,
        });
        Ok(())
    }
}
