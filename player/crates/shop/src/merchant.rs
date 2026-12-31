use crate::shop::{GOLD, INK, label};
use bevy::prelude::*;
use mota_attributes::Gold;
use mota_characters::Hero;
use mota_image::LoadedImages;
use mota_inventory::Inventory;
use mota_shop_rules::{Quote, Side, TradeVisit};
use mota_shops::Merchant;
use player_window::GameCanvas;

const LINE: Color = Color::srgb_u8(67, 83, 116);
const MUTED: Color = Color::srgb_u8(159, 172, 198);
const ROWS: usize = 8;

#[derive(Component)]
pub(super) struct MerchantPanel;

pub(super) fn sync(
    hero: Option<Single<(Ref<TradeVisit>, Ref<Inventory>, Ref<Gold>), With<Hero>>>,
    merchants: Query<&Merchant>,
    panels: Query<Entity, With<MerchantPanel>>,
    images: Res<LoadedImages>,
    canvas: Res<GameCanvas>,
    mut commands: Commands,
) -> Result {
    let Some(hero) = hero else {
        for panel in &panels {
            commands.entity(panel).despawn();
        }
        return Ok(());
    };
    let (visit, bag, gold) = hero.into_inner();
    if !visit.is_changed() && !bag.is_changed() && !gold.is_changed() {
        return Ok(());
    }
    for panel in &panels {
        commands.entity(panel).despawn();
    }
    let shop = merchants.get(visit.merchant)?;
    let panel = commands
        .spawn((
            MerchantPanel,
            Name::new("ItemShop"),
            ChildOf(canvas.root),
            Pickable::IGNORE,
            ZIndex(2),
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                left: px(0),
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(3)),
                padding: UiRect::axes(px(64), px(24)),
                ..default()
            },
            BorderColor::all(GOLD),
            BackgroundColor(INK),
        ))
        .id();
    header(&mut commands, panel, shop, &images, gold.0, &visit)?;
    let quotes: Vec<_> = visit.side.list(shop, &bag, *gold).collect();
    let start = visit.selected.unwrap_or_default() / ROWS * ROWS;
    let caption = if visit.side == Side::Buy {
        "买价"
    } else {
        "卖价"
    };
    commands.spawn((
        ChildOf(panel),
        row(60.),
        children![
            cell("物品", 840., MUTED),
            cell("持有", 300., MUTED),
            cell(caption, 260., MUTED)
        ],
    ));
    if quotes.is_empty() {
        let empty = if visit.side == Side::Sell {
            "没有可出售的物品"
        } else {
            "没有可购买的物品"
        };
        commands.spawn((
            ChildOf(panel),
            row(88.),
            children![label(empty, 32., MUTED)],
        ));
    }
    for (i, quote) in quotes.iter().enumerate().skip(start).take(ROWS) {
        let selected = visit.selected == Some(i);
        let color = if quote.balance.is_err() {
            MUTED
        } else if selected {
            GOLD
        } else {
            Color::WHITE
        };
        let item = quote.goods.item.image;
        let icon = images.image(item).ok_or("商品图标未加载")?.clone();
        let count = quote
            .count
            .map_or_else(|| "—".to_owned(), |n| n.to_string());
        commands.spawn((
            ChildOf(panel),
            Node {
                border: UiRect::all(px(2)),
                ..row(66.)
            },
            BorderColor::all(if selected { GOLD } else { Color::NONE }),
            BackgroundColor(if selected {
                Color::srgb_u8(88, 61, 36)
            } else {
                Color::NONE
            }),
            children![
                (
                    Node {
                        width: px(44),
                        height: px(44),
                        margin: UiRect::right(px(24)),
                        ..default()
                    },
                    ImageNode::new(icon)
                ),
                cell(item.name, 770., color),
                cell(count, 300., color),
                cell(format!("{} 金币", quote.price), 260., color)
            ],
        ));
    }
    let selected = visit.selected.and_then(|i| quotes.get(i));
    detail(&mut commands, panel, selected, visit.side, gold.0);
    Ok(())
}

fn row(height: f32) -> Node {
    Node {
        height: px(height),
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(30)),
        ..default()
    }
}

fn cell(value: impl Into<String>, width: f32, color: Color) -> impl Bundle {
    (
        Node {
            width: px(width),
            ..default()
        },
        label(value, 30., color),
    )
}

fn header(
    commands: &mut Commands,
    panel: Entity,
    shop: &Merchant,
    images: &LoadedImages,
    gold: u32,
    visit: &TradeVisit,
) -> Result {
    let frame = shop.appearance;
    let mut portrait = ImageNode::new(
        images
            .image(frame.atlas.image)
            .ok_or("商人图片未加载")?
            .clone(),
    );
    portrait.rect = Some(frame.region().ok_or("商人图集帧无效")?.as_rect());
    commands.spawn((
        ChildOf(panel),
        row(106.),
        children![
            (
                Node {
                    width: px(76),
                    height: px(76),
                    margin: UiRect::right(px(24)),
                    ..default()
                },
                portrait
            ),
            label(shop.name, 44., GOLD),
            (
                Node {
                    margin: UiRect::left(Val::Auto),
                    ..default()
                },
                label(format!("{gold} 金币"), 36., GOLD)
            )
        ],
    ));
    let tabs = commands
        .spawn((
            ChildOf(panel),
            Node {
                column_gap: px(24),
                height: px(76),
                ..default()
            },
        ))
        .id();
    for (side, title) in [(Side::Buy, "购买"), (Side::Sell, "出售")] {
        let active = visit.side == side;
        let focus = active && visit.selected.is_none();
        commands.spawn((
            ChildOf(tabs),
            Node {
                flex_grow: 1.,
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(if focus {
                GOLD
            } else {
                Color::srgb_u8(27, 38, 68)
            }),
            BorderColor::all(if active { GOLD } else { LINE }),
            children![label(
                title,
                34.,
                if focus {
                    INK
                } else if active {
                    GOLD
                } else {
                    Color::WHITE
                }
            )],
        ));
    }
    Ok(())
}

fn detail(commands: &mut Commands, panel: Entity, selected: Option<&Quote>, side: Side, gold: u32) {
    let details = commands
        .spawn((
            ChildOf(panel),
            Node {
                margin: UiRect::top(Val::Auto),
                padding: UiRect::axes(px(30), px(16)),
                height: px(124),
                border: UiRect::top(px(2)),
                flex_direction: FlexDirection::Column,
                row_gap: px(10),
                ..default()
            },
            BorderColor::all(LINE),
        ))
        .id();
    if let Some(quote) = selected {
        let item = &quote.goods.item;
        commands.spawn((
            ChildOf(details),
            label(
                format!("{}　{}", item.image.name, item.effect.0),
                30.,
                Color::WHITE,
            ),
        ));
        let (text, color) = match quote.balance {
            Ok(after) => {
                let verb = if side == Side::Buy {
                    "购买"
                } else {
                    "出售"
                };
                (
                    format!("{verb} 1 件　　金币　{gold} → {after}"),
                    Color::srgb_u8(113, 224, 255),
                )
            }
            Err(missing) => (
                format!("金币不足，还差 {missing} 枚。"),
                Color::srgb_u8(255, 138, 132),
            ),
        };
        commands.spawn((ChildOf(details), label(text, 30., color)));
    } else {
        let greeting = if side == Side::Buy {
            "看看有什么用得上的吧。"
        } else {
            "有什么想卖给我的吗？"
        };
        commands.spawn((ChildOf(details), label(greeting, 30., Color::WHITE)));
    }
}
