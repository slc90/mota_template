use crate::menu::ITEMS;
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use player_lifecycle::{GameMenuChoice, Screen};
use player_window::{GameCanvas, SIDEBAR_WIDTH};

/// 根据 Player 的界面状态挂载菜单，复用 Widgetry 列表的主题色。
pub struct GameMenuPlugin;

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct Panel;

#[derive(Component)]
struct Sidebar;

#[derive(Component)]
pub(super) struct RightPanel;

#[derive(Component)]
struct Row(Option<GameMenuChoice>);

impl Plugin for GameMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (
                mount.run_if(resource_changed::<Screen>),
                paint,
                player_monster_handbook::show,
                crate::items::show,
                crate::settings::show,
            )
                .chain()
                .before(bevy::ui::UiSystems::Prepare),
        );
    }
}

fn mount(
    screen: Res<Screen>,
    canvas: Res<GameCanvas>,
    roots: Query<Entity, With<MenuRoot>>,
    right: Query<Entity, With<RightPanel>>,
    mut commands: Commands,
) {
    if !matches!(
        *screen,
        Screen::GameMenu(_)
            | Screen::GameSettings(_)
            | Screen::Items { .. }
            | Screen::MonsterHandbook(_)
            | Screen::MonsterDetail(_)
    ) {
        for root in &roots {
            commands.entity(root).despawn();
        }
        return;
    }
    if !roots.is_empty() {
        // 存读档只在确认后打开选档画面，左栏浏览时没有预览内容。
        if matches!(
            *screen,
            Screen::GameMenu(None | Some(GameMenuChoice::Load | GameMenuChoice::Save))
        ) {
            for panel in &right {
                commands.entity(panel).despawn_children();
            }
        }
        return;
    }
    let root = commands
        .spawn((
            MenuRoot,
            Name::new("GameMenu"),
            ZIndex(1),
            ChildOf(canvas.root),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
        ))
        .id();
    let left = panel(&mut commands, root, false);
    commands.entity(left).insert(Sidebar);
    let right = panel(&mut commands, root, true);
    commands.entity(right).insert((
        RightPanel,
        player_monster_handbook::HandbookPanel::default(),
    ));
    if ITEMS.is_empty() {
        row(&mut commands, left, None, "Esc / X 返回游戏");
    } else {
        for item in ITEMS {
            row(&mut commands, left, Some(item.choice), item.label);
        }
    }
}

fn panel(commands: &mut Commands, parent: Entity, expand: bool) -> Entity {
    commands
        .spawn((
            Panel,
            ChildOf(parent),
            Pickable::IGNORE,
            Node {
                width: if expand { px(0) } else { px(SIDEBAR_WIDTH) },
                flex_grow: if expand { 1. } else { 0. },
                height: percent(100),
                min_width: px(0),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(px(1)),
                ..default()
            },
            BackgroundColor::default(),
            BorderColor::default(),
        ))
        .id()
}

fn row(commands: &mut Commands, parent: Entity, choice: Option<GameMenuChoice>, label: &str) {
    commands.spawn((
        Row(choice),
        ChildOf(parent),
        Pickable::IGNORE,
        Node {
            width: percent(100),
            padding: UiRect::axes(px(12), px(10)),
            ..default()
        },
        Text::new(label),
        TextFont {
            font_size: FontSize::Px(18.),
            ..default()
        },
        BackgroundColor::default(),
    ));
}

fn paint(
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    mut sidebar: Query<&mut Node, With<Sidebar>>,
    mut panels: Query<(&mut BackgroundColor, &mut BorderColor), With<Panel>>,
    mut rows: Query<(&Row, &mut BackgroundColor, &mut TextColor), Without<Panel>>,
) {
    let selected = match *screen {
        Screen::GameMenu(selected) => selected,
        Screen::GameSettings(_) => Some(GameMenuChoice::Settings),
        Screen::Items { .. } => Some(GameMenuChoice::Items),
        Screen::MonsterHandbook(_) | Screen::MonsterDetail(_) => {
            Some(GameMenuChoice::MonsterHandbook)
        }
        _ => return,
    };
    if !screen.is_changed() && !theme.is_changed() {
        return;
    }
    // 物品页和怪物详情页使用整个画布。
    for mut node in &mut sidebar {
        node.display = if matches!(*screen, Screen::MonsterDetail(_) | Screen::Items { .. }) {
            Display::None
        } else {
            Display::Flex
        };
    }
    let colors = &theme.list_view;
    let panel = colors.container.normal;
    for (mut background, mut border) in &mut panels {
        background.set_if_neq(BackgroundColor(panel.background));
        border.set_if_neq(BorderColor::all(panel.border));
    }
    for (row, mut background, mut text) in &mut rows {
        let color = match row.0 {
            None => {
                text.0 = panel.foreground;
                continue;
            }
            Some(_) if row.0 == selected => colors.item.selected,
            Some(_) => colors.item.normal,
        };
        background.set_if_neq(BackgroundColor(color.background));
        text.set_if_neq(TextColor(color.foreground));
    }
}
