use bevy::{picking::cursor::EntityCursor, prelude::*, text::FontSize, window::SystemCursorIcon};
use bevy_widgetry::text::WidgetryText;

pub(super) const PANEL: Color = Color::srgb_u8(28, 33, 44);
pub(super) const INK: Color = Color::srgb_u8(233, 239, 249);
pub(super) const MUTED: Color = Color::srgb_u8(162, 180, 207);
pub(super) const BLUE: Color = Color::srgb_u8(134, 198, 255);
pub(super) const TILE: Color = Color::srgb_u8(38, 47, 64);
pub(super) const SELECTED: Color = Color::srgb_u8(40, 75, 123);

pub(super) fn text(
    c: &mut Commands,
    parent: Entity,
    label: impl Into<String>,
    size: f32,
    color: Color,
) -> Entity {
    let id = c
        .spawn((
            ChildOf(parent),
            Text::new(label),
            WidgetryText,
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    WidgetryText::set_color(c, id, color);
    id
}

#[derive(Component)]
pub(super) struct Base(pub Color);
pub(super) fn button(
    c: &mut Commands,
    parent: Entity,
    name: impl Into<String>,
    base: Color,
) -> Entity {
    c.spawn((
        ChildOf(parent),
        Name::new(name.into()),
        Node {
            column_gap: px(8),
            min_height: px(35),
            align_items: AlignItems::Center,
            padding: UiRect::axes(px(10), px(7)),
            border_radius: BorderRadius::all(px(6)),
            flex_shrink: 0.,
            ..default()
        },
        EntityCursor::System(SystemCursorIcon::Pointer),
        Base(base),
        BackgroundColor(base),
    ))
    .observe(
        |e: On<PointerOver>, mut colors: Query<&mut BackgroundColor, With<Base>>| {
            if let Ok(mut color) = colors.get_mut(e.entity) {
                color.0 = Color::srgb_u8(57, 83, 118)
            }
        },
    )
    .observe(
        |e: On<PointerOut>, mut colors: Query<(&Base, &mut BackgroundColor)>| {
            if let Ok((base, mut color)) = colors.get_mut(e.entity) {
                color.0 = base.0
            }
        },
    )
    .id()
}

pub(super) fn column(c: &mut Commands, parent: Entity) -> Entity {
    c.spawn((
        ChildOf(parent),
        Node {
            flex_direction: FlexDirection::Column,
            flex_shrink: 0.,
            row_gap: px(6),
            padding: UiRect::all(px(10)),
            border_radius: BorderRadius::all(px(7)),
            ..default()
        },
        BackgroundColor(TILE),
    ))
    .id()
}
