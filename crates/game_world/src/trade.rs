use crate::{Recording, Route, Step, undo};
use bevy::prelude::*;
use mota_attributes::{Defense, Gold, Health};
use mota_control::HeroControl;
use mota_inventory::Inventory;
use mota_map_index::InstanceHandle;
use mota_shop_rules::{Side, TradeVisit};
use mota_shops::Merchant;

/// 只在确认成交时记录当前格的进度。商店选择不属于恢复后的地图状态。
pub fn trade(world: &mut World, hero: Entity) -> Result<bool> {
    let visit = *world
        .get::<TradeVisit>(hero)
        .ok_or("勇士没有进入物品商店")?;
    let row = visit.selected.ok_or("尚未选择交易物品")?;
    let (&merchant, &id) = world
        .entity(visit.merchant)
        .components::<(&Merchant, &InstanceHandle)>();
    let (bag, &gold) = world.entity(hero).components::<(&Inventory, &Gold)>();
    let quote = visit
        .side
        .list(&merchant, bag, gold)
        .nth(row)
        .ok_or("物品不在当前交易列表中")?;
    if quote.balance.is_err() {
        return Ok(false);
    }
    let playing = !world.contains_resource::<Route>();
    if playing && mota_settings::undo::TRADE {
        undo::record_current(world, hero)?;
    }
    let (mut bag, mut gold, mut health, mut defense, mut current) = world
        .query::<(
            &mut Inventory,
            &mut Gold,
            &mut Health,
            &mut Defense,
            &mut TradeVisit,
        )>()
        .get_mut(world, hero)?;
    quote.settle(&mut bag, &mut gold, &mut health, &mut defense)?;
    if visit.side == Side::Sell && quote.count == Some(1) {
        let remaining = visit.side.list(&merchant, &bag, *gold).count();
        current.selected = remaining.checked_sub(1).map(|last| last.min(row));
    }
    if playing && let Some(mut recording) = world.get_resource_mut::<Recording>() {
        recording.menu_action(
            Step::Trade {
                merchant: id,
                side: visit.side,
                row,
            },
            mota_settings::undo::TRADE,
        );
    }
    Ok(true)
}

/// 离店时归还地图操作权。
pub fn leave_merchant(world: &mut World, hero: Entity) {
    world
        .entity_mut(hero)
        .remove::<TradeVisit>()
        .insert(HeroControl::Free);
}

/// 回放可以从任一笔成交前的地图快照继续，重新定位商人与对应列表。
pub fn replay_trade(
    world: &mut World,
    hero: Entity,
    id: InstanceHandle,
    side: Side,
    row: usize,
) -> Result {
    let merchant = mota_interaction::current_object(world, id)
        .filter(|&e| world.get::<Merchant>(e).is_some())
        .ok_or("录像中找不到物品商人")?;
    world.entity_mut(hero).insert((
        HeroControl::Shopping,
        TradeVisit {
            merchant,
            side,
            selected: Some(row),
        },
    ));
    Ok(())
}
