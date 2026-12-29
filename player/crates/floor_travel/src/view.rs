use bevy::{prelude::*, text::FontSize, ui::UiSystems};
use mota_image::LoadedImages;
use mota_image::items::TELEPORTER;
use mota_travel::Destinations;
use player_lifecycle::Screen;
use player_window::{GameCanvas, SIDEBAR_WIDTH};

/// 在状态栏的位置显示楼层选择界面。
pub struct FloorTravelPlugin;

impl Plugin for FloorTravelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            player_keyboard::AfterInput,
            crate::sync_preview.run_if(resource_changed::<Screen>),
        )
        .add_systems(PostUpdate, show.before(UiSystems::Prepare));
    }
}

#[derive(Component)]
struct Sidebar;

fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    canvas: Res<GameCanvas>,
    images: Res<LoadedImages>,
    choices: Destinations,
    roots: Query<Entity, With<Sidebar>>,
) -> Result {
    if !screen.is_changed() {
        return Ok(());
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Screen::FloorSelect(selected) = *screen else {
        return Ok(());
    };
    let entries = choices.list();
    let Some(index) = entries.iter().position(|entry| entry.0 == selected) else {
        return Ok(());
    };
    let floor = entries[index].1;
    let gold = Color::srgb_u8(255, 214, 129);
    let border = BorderColor::all(gold.with_alpha(0.55));
    let bar = commands
        .spawn((
            Sidebar,
            Name::new("FloorSelect"),
            ChildOf(canvas.root),
            ZIndex(1),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: px(SIDEBAR_WIDTH),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                border: UiRect::right(px(2)),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(17, 24, 48)),
            border,
        ))
        .id();
    let header = commands
        .spawn((
            ChildOf(bar),
            Node {
                height: px(112),
                margin: UiRect::horizontal(px(20)),
                align_items: AlignItems::Center,
                column_gap: px(20),
                border: UiRect::bottom(px(1)),
                ..default()
            },
            border,
        ))
        .id();
    commands.spawn((
        ChildOf(header),
        ImageNode::new(
            images
                .image(TELEPORTER)
                .ok_or("楼层传送器图片未加载")?
                .clone(),
        ),
        Node {
            width: px(56),
            height: px(56),
            ..default()
        },
    ));
    commands.spawn((ChildOf(header), text(floor.tower.name(), 30., gold)));

    const ROWS: usize = 10;
    let first = entries.partition_point(|entry| entry.1.tower < floor.tower);
    let end = entries.partition_point(|entry| entry.1.tower <= floor.tower);
    let multi = end - first < entries.len();
    let start = index.saturating_sub(ROWS - 1).max(first);
    let body = commands
        .spawn((
            ChildOf(bar),
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.,
                padding: UiRect::axes(px(16), px(20)),
                row_gap: px(6),
                ..default()
            },
        ))
        .id();
    for (entity, _, name) in entries[start..end].iter().take(ROWS) {
        let active = *entity == selected;
        let row = commands
            .spawn((
                ChildOf(body),
                Node {
                    padding: UiRect::horizontal(px(20)),
                    height: px(56),
                    align_items: AlignItems::Center,
                    border: UiRect::left(px(4)),
                    ..default()
                },
                BorderColor::all(if active { gold } else { Color::NONE }),
                BackgroundColor(if active {
                    Color::srgb_u8(48, 67, 109)
                } else {
                    Color::NONE
                }),
            ))
            .id();
        commands.spawn((
            ChildOf(row),
            text(name.as_str(), 26., if active { gold } else { Color::WHITE }),
        ));
    }
    let footer = commands
        .spawn((
            ChildOf(bar),
            Node {
                margin: UiRect::horizontal(px(20)),
                padding: UiRect::vertical(px(20)),
                border: UiRect::top(px(1)),
                flex_direction: FlexDirection::Column,
                row_gap: px(8),
                ..default()
            },
            border,
        ))
        .id();
    if multi {
        commands.spawn((ChildOf(footer), text("Q / E　切换塔", 20., Color::WHITE)));
    }
    commands.spawn((ChildOf(footer), text("Enter　传送", 20., gold)));
    commands.spawn((ChildOf(footer), text("Esc / X　取消", 20., Color::WHITE)));
    Ok(())
}

fn text(value: &str, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(value),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
        TextColor(color),
        Pickable::IGNORE,
    )
}
