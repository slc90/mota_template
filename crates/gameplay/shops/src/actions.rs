use crate::{ShopPurchases, ShopVisit};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_attributes::{Attack, Defense, Gold, Health};
use mota_characters::Hero;
use mota_control::{ControlOwner, HeroControl};
use mota_event::{Action, FlowId};
use mota_interaction::{Interact, InteractionOutcome};
use mota_shops::{GOLD_SHOP, Upgrade};

/// 显示金币商店的选项或金币不足提示。
#[derive(Action)]
#[viewer("显示金币商店的选项或金币不足提示")]
pub struct OpenShop;

impl Action<Interact> for OpenShop {
    type Params = (
        Single<
            'static,
            'static,
            (
                Entity,
                &'static Gold,
                &'static mut HeroControl,
                Option<&'static ControlOwner>,
            ),
            With<Hero>,
        >,
        Res<'static, ShopPurchases>,
        Commands<'static, 'static>,
        Res<'static, FlowId>,
    );

    fn execute(
        &self,
        _: &Interact,
        (hero, purchases, mut commands, run): SystemParamItem<Self::Params>,
    ) -> Result {
        let (id, gold, mut control, owner) = hero.into_inner();
        if let Some(owner) = owner {
            tracing::error!(hero=?id,holder=%owner,request=%*run,"勇士已被其他流程接管，无法进入商店");
            return Ok(());
        }
        if !matches!(*control, HeroControl::Free | HeroControl::Interacting) {
            tracing::error!(hero=?id,holder=?*control,request=%*run,"勇士当前无法进入商店");
            return Ok(());
        }
        commands.entity(id).insert(ControlOwner::new(*run));
        *control = HeroControl::Shopping;
        commands.entity(id).insert(if gold.0 >= purchases.price() {
            ShopVisit::Choosing(0)
        } else {
            ShopVisit::Insufficient
        });
        Ok(())
    }
}

/// 购买时扣除金币、提升选定的属性并更新全塔价格，随后离开商店。
#[derive(Action)]
#[viewer("购买时扣除金币、提升选定的属性并更新全塔价格，随后离开商店")]
pub struct CloseShop;

impl Action<Interact> for CloseShop {
    type Params = (
        Single<
            'static,
            'static,
            (
                Entity,
                Option<&'static ShopVisit>,
                Option<&'static ControlOwner>,
                &'static mut HeroControl,
                &'static mut Gold,
                &'static mut Attack,
                &'static mut Defense,
                &'static mut Health,
            ),
            With<Hero>,
        >,
        ResMut<'static, ShopPurchases>,
        Commands<'static, 'static>,
        Res<'static, FlowId>,
    );

    fn execute(
        &self,
        msg: &Interact,
        (hero, mut purchases, mut commands, run): SystemParamItem<Self::Params>,
    ) -> Result {
        let (id, visit, owner, mut control, mut gold, mut attack, mut defense, mut health) =
            hero.into_inner();
        let (HeroControl::Shopping, Some(&answer)) = (*control, visit) else {
            return Ok(());
        };
        if !owner.is_some_and(|o| o.contains(*run)) {
            return Ok(());
        }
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
                commands.trigger(InteractionOutcome::Purchase(msg.0));
            }
        }
        commands.entity(id).remove::<(ShopVisit, ControlOwner)>();
        *control = HeroControl::Free;
        Ok(())
    }
}
