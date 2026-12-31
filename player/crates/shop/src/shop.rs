use bevy::{prelude::*, text::FontSize};
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_shop_rules::ShopPurchases;
use mota_shop_rules::ShopVisit;
use mota_shops::GOLD_SHOP;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

pub(super) const GOLD: Color = Color::srgb_u8(255, 214, 129);
pub(super) const INK: Color = Color::srgb_u8(17, 24, 48);

#[derive(Component)]
pub(super) struct ShopPanel;

pub(super) fn sync(
    hero: Single<(Ref<HeroControl>, Option<Ref<ShopVisit>>), With<Hero>>,
    purchases: Res<ShopPurchases>,
    canvas: Res<GameCanvas>,
    panels: Query<Entity, With<ShopPanel>>,
    mut commands: Commands,
) {
    let (control, visit) = hero.into_inner();
    if !control.is_changed()
        && !visit.as_ref().is_some_and(|v| v.is_changed())
        && !purchases.is_changed()
    {
        return;
    }
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let (HeroControl::Shopping, Some(&visit)) = (*control, visit.as_deref()) else {
        return;
    };
    let selected = match visit {
        ShopVisit::Insufficient => None,
        ShopVisit::Choosing(index) => Some(index),
        ShopVisit::Buy(_) | ShopVisit::Leave => return,
    };
    let price = purchases.price();
    let overlay = commands
        .spawn((
            ShopPanel,
            Name::new("GoldShop"),
            ChildOf(canvas.root),
            Pickable::IGNORE,
            ZIndex(1),
            Node {
                position_type: PositionType::Absolute,
                left: px(SIDEBAR_WIDTH),
                right: px(SIDEBAR_WIDTH),
                top: px(0),
                bottom: px(0),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::srgba_u8(7, 11, 24, 90)),
        ))
        .id();
    let panel = commands
        .spawn((
            ChildOf(overlay),
            Pickable::IGNORE,
            Node {
                width: px(460),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                padding: UiRect::all(px(24)),
                row_gap: px(10),
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(INK),
            BorderColor::all(GOLD),
        ))
        .id();
    let Some(selected) = selected else {
        commands.spawn((ChildOf(panel), label("金币不足", 32., GOLD)));
        commands.spawn((
            ChildOf(panel),
            label(format!("本次购买需要 {price} 枚金币"), 26., Color::WHITE),
        ));
        return;
    };
    commands.spawn((ChildOf(panel), label(GOLD_SHOP.name, 32., GOLD)));
    commands.spawn((
        ChildOf(panel),
        Node {
            margin: UiRect::bottom(px(10)),
            ..default()
        },
        label(
            format!("花费 {price} 枚金币，选择一项提升"),
            24.,
            Color::WHITE,
        ),
    ));
    for (index, offer) in GOLD_SHOP.offers.iter().enumerate() {
        let (background, foreground) = if index == selected {
            (GOLD, INK)
        } else {
            (Color::NONE, Color::WHITE)
        };
        commands.spawn((
            ChildOf(panel),
            Pickable::IGNORE,
            Node {
                width: percent(100),
                height: px(58),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(background),
            children![label(offer.to_string(), 28., foreground)],
        ));
    }
}

pub(super) fn label(value: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Pickable::IGNORE,
        Text::new(value.into()),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
    )
}
