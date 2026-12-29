use bevy::prelude::*;
use mota_shop_rules::ShopVisit;
use mota_shops::GOLD_SHOP;
use player_keyboard::{HandleInput, KeyChange, MenuAction};
use player_lifecycle::Screen;

/// 注册当前功能的按键处理。
pub fn install_input(app: &mut App) {
    app.add_systems(
        HandleInput,
        handle.run_if(|key: Res<KeyChange>| {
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
