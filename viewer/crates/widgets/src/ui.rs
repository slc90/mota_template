use bevy::{picking::cursor::EntityCursor, prelude::*, text::FontSize, window::SystemCursorIcon};
use bevy_widgetry::text::WidgetryText;

/// 侧栏背景。
pub const PANEL: Color = Color::srgb_u8(28, 33, 44);
/// 正文。
pub const INK: Color = Color::srgb_u8(233, 239, 249);
/// 辅助文字。
pub const MUTED: Color = Color::srgb_u8(162, 180, 207);
/// 强调文字与图标。
pub const BLUE: Color = Color::srgb_u8(134, 198, 255);
/// 信息卡片背景。
pub const TILE: Color = Color::srgb_u8(38, 47, 64);
/// 选中行背景。
pub const SELECTED: Color = Color::srgb_u8(40, 75, 123);

/// 在容器中添加不拦截指针的文本。
pub fn text(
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

/// 指针移出时恢复的背景色。
#[derive(Component)]
pub struct Base(pub Color);

/// 带悬停效果的按钮容器。
pub fn button(c: &mut Commands, parent: Entity, name: impl Into<String>, base: Color) -> Entity {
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

/// 纵向排列详情的卡片。
pub fn column(c: &mut Commands, parent: Entity) -> Entity {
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

#[derive(Component)]
struct Branch {
    body: Entity,
    arrow: Entity,
}

/// 创建可折叠的分组，返回用于挂载子项的容器。
pub fn folder(c: &mut Commands, tree: Entity, name: String, group: &str) -> Entity {
    let header = button(c, tree, name, Color::NONE);
    let arrow = text(c, header, "−", 18., MUTED);
    text(c, header, group, 16., INK);
    let body = c
        .spawn((
            ChildOf(tree),
            Node {
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.,
                row_gap: px(3),
                margin: UiRect::left(px(15)),
                ..default()
            },
        ))
        .id();
    c.entity(header)
        .insert(Branch { body, arrow })
        .observe(toggle);
    body
}

fn toggle(
    e: On<PointerClick>,
    branches: Query<&Branch>,
    mut nodes: Query<&mut Node>,
    mut icons: Query<&mut Text>,
) -> Result {
    if e.button != PointerButton::Primary {
        return Ok(());
    }
    let branch = branches.get(e.entity)?;
    let mut node = nodes.get_mut(branch.body)?;
    let collapsed = node.display == Display::None;
    node.display = if collapsed {
        Display::Flex
    } else {
        Display::None
    };
    icons.get_mut(branch.arrow)?.0 = if collapsed { "−" } else { "+" }.into();
    Ok(())
}
