mod ailments;
mod attributes;

pub(super) use ailments::sync as sync_ailments;
pub(super) use attributes::sync as sync_attributes;

use bevy::{prelude::*, text::FontSize};
use mota_characters::Hero;
use mota_grid::MapSize;
use mota_map_index::CurrentMap;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

#[derive(Component)]
pub(super) struct Portrait;
#[derive(Component)]
pub(super) struct FloorName;

pub(super) fn spawn(
    mut commands: Commands,
    canvas: Res<GameCanvas>,
    images: Res<mota_image::LoadedImages>,
) -> Result {
    let gold = Color::srgb_u8(255, 214, 129);
    let bar = commands
        .spawn((
            Name::new("StatusBar"),
            ChildOf(canvas.root),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: px(SIDEBAR_WIDTH),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                border: UiRect::right(px(2)),
                ..default()
            },
            BorderColor::all(gold.with_alpha(0.55)),
            BackgroundColor(Color::srgb_u8(17, 24, 48)),
        ))
        .id();
    let header = commands
        .spawn((
            ChildOf(bar),
            Pickable::IGNORE,
            Node {
                height: px(112),
                margin: UiRect::horizontal(px(20)),
                align_items: AlignItems::Center,
                column_gap: px(20),
                border: UiRect::bottom(px(1)),
                ..default()
            },
            BorderColor::all(gold.with_alpha(0.55)),
        ))
        .id();
    commands.spawn((
        ChildOf(header),
        Portrait,
        Pickable::IGNORE,
        ImageNode::new(
            images
                .image(Hero::portrait())
                .ok_or("勇士状态栏图片未加载")?
                .clone(),
        ),
        Node {
            width: px(64),
            flex_shrink: 0.,
            ..default()
        },
    ));
    commands.spawn((
        ChildOf(header),
        FloorName,
        Pickable::IGNORE,
        Text::default(),
        TextFont {
            font_size: FontSize::Px(28.),
            ..default()
        },
        TextColor(gold),
    ));
    attributes::spawn(&mut commands, bar);
    ailments::spawn(&mut commands, bar);
    Ok(())
}

fn label(text: &str, color: Color) -> impl Bundle {
    (
        Pickable::IGNORE,
        Text::new(text),
        TextFont {
            font_size: FontSize::Px(26.),
            ..default()
        },
        TextColor(color),
    )
}

pub(super) fn sync(
    current: Res<CurrentMap>,
    floors: Query<Ref<Name>, With<MapSize>>,
    mut label: Single<&mut Text, With<FloorName>>,
) {
    let Ok(floor) = floors.get(current.0) else {
        return;
    };
    if current.is_changed() || floor.is_changed() || label.is_added() {
        label.0 = floor.as_str().to_owned();
    }
}
