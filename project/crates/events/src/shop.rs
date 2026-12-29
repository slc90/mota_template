use crate::{HeroControl, Interact};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_event::Action;
use mota_project_database::{
    attributes::{Attack, Defense, Gold, Health},
    characters::Hero,
    shops::{GOLD_SHOP, Upgrade},
};

/// 本局全塔金币商店的成功购买次数。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct ShopPurchases(u32);

impl ShopPurchases {
    /// 当前购买任一项需要的金币数。
    pub fn price(&self) -> u32 {
        GOLD_SHOP.first_price + self.0 * GOLD_SHOP.price_step
    }
}

/// 勇士本次与商店的交互。确认或取消后由事件结算并交还操作权。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Reflect)]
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

#[derive(Action)]
#[viewer("显示金币商店的选项或金币不足提示")]
pub(super) struct OpenShop;

impl Action<Interact> for OpenShop {
    type Params = (
        Single<'static, 'static, (&'static Gold, &'static mut HeroControl), With<Hero>>,
        Res<'static, ShopPurchases>,
    );

    fn execute(&self, _: &Interact, (hero, purchases): SystemParamItem<Self::Params>) -> Result {
        let (gold, mut control) = hero.into_inner();
        *control = HeroControl::Shopping(if gold.0 >= purchases.price() {
            ShopVisit::Choosing(0)
        } else {
            ShopVisit::Insufficient
        });
        Ok(())
    }
}

#[derive(Action)]
#[viewer("购买时扣除金币、提升选定的属性并更新全塔价格，随后离开商店")]
pub(super) struct CloseShop;

impl Action<Interact> for CloseShop {
    type Params = (
        Single<
            'static,
            'static,
            (
                &'static mut HeroControl,
                &'static mut Gold,
                &'static mut Attack,
                &'static mut Defense,
                &'static mut Health,
            ),
            With<Hero>,
        >,
        ResMut<'static, ShopPurchases>,
    );

    fn execute(
        &self,
        _: &Interact,
        (hero, mut purchases): SystemParamItem<Self::Params>,
    ) -> Result {
        let (mut control, mut gold, mut attack, mut defense, mut health) = hero.into_inner();
        let HeroControl::Shopping(answer) = *control else {
            return Ok(());
        };
        if let ShopVisit::Buy(index) = answer {
            let price = purchases.price();
            let offer = GOLD_SHOP.offers.get(index).ok_or("金币商店没有该选项")?;
            if let Some(balance) = gold.0.checked_sub(price) {
                match *offer {
                    Upgrade::Attack(n) => attack.0 += n,
                    Upgrade::Defense(n) => defense.0 += n,
                    Upgrade::Health(n) => health.0 += n,
                }
                gold.0 = balance;
                purchases.0 += 1;
            }
        }
        *control = HeroControl::Free;
        Ok(())
    }
}
