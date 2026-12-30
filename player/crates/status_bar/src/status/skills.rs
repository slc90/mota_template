use bevy::{prelude::*, text::FontSize};
use mota_battle::BattleSkills;
use mota_image::{ImageInfo, LoadedImages};

const GOLD: Color = Color::srgb_u8(255, 214, 129);
const CYAN: Color = Color::srgb_u8(113, 224, 255);

pub(super) fn spawn(
    commands: &mut Commands,
    bar: Entity,
    images: &LoadedImages,
    skills: &BattleSkills,
) -> Result {
    commands.spawn((
        ChildOf(bar),
        Pickable::IGNORE,
        Node {
            height: px(88),
            align_items: AlignItems::Center,
            border: UiRect::bottom(px(1)),
            ..default()
        },
        BorderColor::all(GOLD.with_alpha(0.55)),
        children![super::label("技能", GOLD)],
    ));
    let grid = commands
        .spawn((
            Name::new("SkillGrid"),
            ChildOf(bar),
            Pickable::IGNORE,
            Node {
                margin: UiRect::top(px(20)),
                column_gap: px(10),
                row_gap: px(12),
                flex_wrap: FlexWrap::Wrap,
                ..default()
            },
        ))
        .id();
    for (index, &(skill, enabled)) in skills.active().iter().enumerate() {
        cell(
            commands,
            grid,
            images,
            skill.icon(),
            Some((index, skill.cost())),
            enabled,
        )?;
    }
    for &skill in skills.passive() {
        cell(commands, grid, images, skill.icon(), None, false)?;
    }
    Ok(())
}

fn cell(
    commands: &mut Commands,
    grid: Entity,
    images: &LoadedImages,
    icon: ImageInfo,
    shortcut: Option<(usize, u32)>,
    enabled: bool,
) -> Result {
    let (edge, fill) = if enabled {
        (GOLD, Color::srgb_u8(88, 61, 36))
    } else {
        (Color::srgb_u8(75, 94, 136), Color::srgb_u8(27, 38, 68))
    };
    let tile = commands
        .spawn((
            ChildOf(grid),
            Pickable::IGNORE,
            Node {
                width: px(86),
                height: px(124),
                border: UiRect::all(px(2)),
                padding: UiRect::top(px(20)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                ..default()
            },
            BorderColor::all(edge),
            BackgroundColor(fill),
        ))
        .id();
    commands.spawn((
        ChildOf(tile),
        Pickable::IGNORE,
        ImageNode::new(images.image(icon).ok_or("技能图标未加载")?.clone()),
        Node {
            width: px(48),
            height: px(48),
            ..default()
        },
    ));
    commands.spawn((
        ChildOf(tile),
        caption(icon.name, if enabled { GOLD } else { Color::WHITE }, 20.),
    ));
    let corner = Node {
        position_type: PositionType::Absolute,
        top: px(0),
        left: px(5),
        ..default()
    };
    if let Some((index, cost)) = shortcut {
        commands.spawn((
            ChildOf(tile),
            corner,
            caption(crate::input::SHORTCUTS[index].2, GOLD, 18.),
        ));
        commands.spawn((
            ChildOf(tile),
            Node {
                position_type: PositionType::Absolute,
                right: px(5),
                bottom: px(0),
                ..default()
            },
            caption(cost.to_string(), CYAN, 18.),
        ));
    } else {
        commands.spawn((
            ChildOf(tile),
            corner,
            caption("被动", Color::srgb_u8(153, 221, 178), 16.),
        ));
    }
    Ok(())
}

fn caption(text: impl Into<String>, color: Color, size: f32) -> impl Bundle {
    (
        Pickable::IGNORE,
        Text::new(text),
        TextColor(color),
        TextFont {
            font_size: FontSize::Px(size),
            ..default()
        },
    )
}
