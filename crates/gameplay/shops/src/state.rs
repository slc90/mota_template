use bevy::prelude::*;
use mota_shops::GOLD_SHOP;

/// 本局全塔金币商店的成功购买次数。
#[derive(serde::Serialize, serde::Deserialize, Clone, Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct ShopPurchases(pub(crate) u32);

impl ShopPurchases {
    /// 当前购买任一项需要的金币数。
    pub fn price(&self) -> u32 {
        GOLD_SHOP.first_price + self.0 * GOLD_SHOP.price_step
    }
}

/// 勇士本次与商店的交互。确认或取消后由事件结算并交还操作权。
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Reflect)]
#[reflect(Component)]
pub enum ShopVisit {
    /// 正在选择，从零开始记录选中项。
    Choosing(usize),
    /// 金币不足，等玩家确认提示。
    Insufficient,
    /// 已确认购买指定选项。
    Buy(usize),
    /// 未购买就离开。
    Leave,
}
