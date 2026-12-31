use crate::menu::ITEMS;
use bevy::{prelude::*, text::FontSize};
use bevy_widgetry::theme::WidgetryTheme;
use player_lifecycle::{GameMenuChoice, ItemFocus, Screen};
use player_window::GameCanvas;

pub(super) const FOCUS_COLOR: Color = Color::srgb_u8(255, 214, 129);

/// 根据 Player 的界面状态挂载菜单，复用 Widgetry 列表的主题色。
pub struct GameMenuPlugin;

#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct Panel;

#[derive(Component)]
pub(super) struct RightPanel;

#[derive(Component)]
struct Row(GameMenuChoice);

impl Plugin for GameMenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (
                mount.run_if(resource_changed::<Screen>),
                paint,
                player_monster_handbook::show,
                crate::book::show,
                crate::items::show,
                crate::equipment::show,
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
            | Screen::Equipment(_)
            | Screen::Items(_)
            | Screen::DialogueBook(_)
            | Screen::MonsterHandbook(_)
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
    let right = panel(&mut commands, root, true);
    commands.entity(right).insert((
        RightPanel,
        player_monster_handbook::HandbookPanel::default(),
    ));
    for item in ITEMS {
        row(&mut commands, left, item.choice, item.label);
    }
}

fn panel(commands: &mut Commands, parent: Entity, expand: bool) -> Entity {
    commands
        .spawn((
            Panel,
            ChildOf(parent),
            Pickable::IGNORE,
            Node {
                width: if expand { px(0) } else { percent(15) },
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

fn row(commands: &mut Commands, parent: Entity, choice: GameMenuChoice, label: &str) {
    commands.spawn((
        Row(choice),
        ChildOf(parent),
        Pickable::IGNORE,
        Node {
            width: percent(100),
            padding: UiRect::axes(px(16), px(14)),
            ..default()
        },
        Text::new(label),
        TextFont {
            font_size: FontSize::Px(25.),
            ..default()
        },
        BackgroundColor::default(),
    ));
}

fn paint(
    screen: Res<Screen>,
    theme: Res<WidgetryTheme>,
    mut panels: Query<(&mut BackgroundColor, &mut BorderColor), With<Panel>>,
    mut rows: Query<(&Row, &mut BackgroundColor, &mut TextColor), Without<Panel>>,
) {
    let selected = match *screen {
        Screen::GameMenu(selected) => selected,
        Screen::GameSettings(_) => Some(GameMenuChoice::Settings),
        Screen::Equipment(_) => Some(GameMenuChoice::Equipment),
        Screen::Items(_) => Some(GameMenuChoice::Items),
        Screen::DialogueBook(_) => Some(GameMenuChoice::DialogueBook),
        Screen::MonsterHandbook(_) => Some(GameMenuChoice::MonsterHandbook),
        _ => return,
    };
    if !screen.is_changed() && !theme.is_changed() {
        return;
    }
    let colors = &theme.list_view;
    let panel = colors.container.normal;
    for (mut background, mut border) in &mut panels {
        background.set_if_neq(BackgroundColor(panel.background));
        border.set_if_neq(BorderColor::all(panel.border));
    }
    for (row, mut background, mut text) in &mut rows {
        let chosen = Some(row.0) == selected;
        let color = if chosen {
            colors.item.selected
        } else {
            colors.item.normal
        };
        background.set_if_neq(BackgroundColor(color.background));
        let focused = chosen
            && (matches!(*screen, Screen::GameMenu(_))
                || matches!(*screen, Screen::Items(selection) if selection.focus == ItemFocus::Sidebar));
        text.set_if_neq(TextColor(if focused {
            FOCUS_COLOR
        } else {
            color.foreground
        }));
    }
}
