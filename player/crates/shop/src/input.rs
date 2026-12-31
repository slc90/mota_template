use bevy::prelude::*;
use mota_shop_rules::ShopVisit;
use mota_shops::GOLD_SHOP;
use player_keyboard::{HandleInput, KeyChange, MenuAction};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        (handle, merchant).run_if(|key: Res<KeyChange>| {
            key.screen == Screen::Playing
                && matches!(key.control, Some(mota_control::HeroControl::Shopping))
                && key.pressed
        }),
    );
}

fn handle(key: Res<KeyChange>, mut visit: Single<&mut ShopVisit, With<mota_characters::Hero>>) {
    if let Some(action) = key.menu() {
        let next = shop_action(**visit, action);
        visit.set_if_neq(next);
    }
}

fn shop_action(visit: ShopVisit, action: MenuAction) -> ShopVisit {
    use ShopVisit::*;
    let count = GOLD_SHOP.offers.len();
    match (visit, action) {
        (Choosing(i), MenuAction::Previous) => Choosing((i + count - 1) % count),
        (Choosing(i), MenuAction::Next) => Choosing((i + 1) % count),
        (Choosing(i), MenuAction::Confirm) => Buy(i),
        (Choosing(_), MenuAction::ToggleMenu) | (Insufficient, MenuAction::Confirm) => Leave,
        _ => visit,
    }
}

fn merchant(
    key: Res<KeyChange>,
    hero: Single<
        (
            Entity,
            &mut mota_shop_rules::TradeVisit,
            &mota_inventory::Inventory,
            &mota_attributes::Gold,
        ),
        With<mota_characters::Hero>,
    >,
    merchants: Query<&mota_shops::Merchant>,
    mut commands: Commands,
) -> Result {
    use mota_shop_rules::Side;
    let (id, mut visit, bag, gold) = hero.into_inner();
    let shop = merchants.get(visit.merchant)?;
    match (visit.selected, key.key) {
        (None, KeyCode::ArrowLeft | KeyCode::ArrowRight) => {
            visit.side = match visit.side {
                Side::Buy => Side::Sell,
                Side::Sell => Side::Buy,
            };
        }
        (None, KeyCode::Enter) => {
            if visit.side.list(shop, bag, *gold).next().is_some() {
                visit.selected = Some(0);
            }
        }
        (Some(i), KeyCode::ArrowUp | KeyCode::ArrowDown) => {
            let len = visit.side.list(shop, bag, *gold).count();
            visit.selected = Some(if key.key == KeyCode::ArrowUp {
                (i + len - 1) % len
            } else {
                (i + 1) % len
            });
        }
        (Some(_), KeyCode::Enter) => {
            commands.queue(move |world: &mut World| mota_game_world::trade(world, id).map(|_| ()))
        }
        (Some(_), KeyCode::Escape | KeyCode::KeyX) => visit.selected = None,
        (None, KeyCode::Escape | KeyCode::KeyX) => {
            commands.queue(move |world: &mut World| mota_game_world::leave_merchant(world, id))
        }
        _ => {}
    }
    Ok(())
}
