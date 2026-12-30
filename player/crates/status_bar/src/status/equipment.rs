use super::{LiveBar, Values, label};
use bevy::prelude::*;
use mota_image::LoadedImages;
use mota_inventory::Slot;
use player_window::SIDEBAR_WIDTH;

pub(super) fn spawn(
    commands: &mut Commands,
    parent: Entity,
    images: &LoadedImages,
    values: &Values,
) -> Result {
    let gold = Color::srgb_u8(255, 214, 129);
    let border = BorderColor::all(gold.with_alpha(0.55));
    let bar = commands
        .spawn((
            Name::new("EquipmentBar"),
            LiveBar,
            ChildOf(parent),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                right: px(0),
                top: px(0),
                width: px(SIDEBAR_WIDTH),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                border: UiRect::left(px(2)),
                padding: UiRect::horizontal(px(20)),
                ..default()
            },
            border,
            BackgroundColor(Color::srgb_u8(17, 24, 48)),
        ))
        .id();
    commands.spawn((
        ChildOf(bar),
        Pickable::IGNORE,
        Node {
            height: px(112),
            align_items: AlignItems::Center,
            border: UiRect::bottom(px(1)),
            ..default()
        },
        border,
        children![label("装备", gold)],
    ));
    for (slot, item) in Slot::ALL.into_iter().zip(values.equipment) {
        let row = commands
            .spawn((
                ChildOf(bar),
                Pickable::IGNORE,
                Node {
                    height: px(80),
                    align_items: AlignItems::Center,
                    column_gap: px(16),
                    ..default()
                },
                children![label(slot.name(), gold)],
            ))
            .id();
        let mut icon = commands.spawn((
            ChildOf(row),
            Pickable::IGNORE,
            Node {
                width: px(48),
                height: px(48),
                ..default()
            },
        ));
        let (name, color) = if let Some(gear) = item {
            let info = gear.image();
            icon.insert(ImageNode::new(
                images.image(info).ok_or("装备图片未加载")?.clone(),
            ));
            (info.name, Color::WHITE)
        } else {
            ("未装备", Color::srgb_u8(159, 172, 198))
        };
        commands.spawn((ChildOf(row), label(name, color)));
    }
    super::skills::spawn(commands, bar, images, &values.skills)
}
