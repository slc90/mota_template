use crate::plugin::TitleRoot;
use bevy::{prelude::*, text::FontSize};
use player_keyboard::MenuAction;
use player_lifecycle::{RecordMode, Records, Screen, Setting, StartGame, TitleChoice};
use player_window::GameCanvas;

const GOLD: Color = Color::srgb_u8(255, 214, 129);
const INK: Color = Color::srgb_u8(15, 20, 36);
const LIGHT: Color = Color::srgb_u8(215, 222, 239);

const OPTIONS: [(TitleChoice, &str); 5] = [
    (TitleChoice::Start, "开始游戏"),
    (TitleChoice::Load, "读档"),
    (TitleChoice::Settings, "游戏设置"),
    (TitleChoice::Replay, "播放录像"),
    (TitleChoice::Exit, "退出游戏"),
];

/// 处理一次标题操作，开局成功后由开局流程切换画面。
pub fn navigate(choice: TitleChoice, action: MenuAction, commands: &mut Commands) -> Screen {
    match action {
        MenuAction::Previous | MenuAction::Next => {
            let index = OPTIONS
                .iter()
                .position(|row| row.0 == choice)
                .unwrap_or_default();
            let delta = if matches!(action, MenuAction::Previous) {
                OPTIONS.len() - 1
            } else {
                1
            };
            Screen::Title(OPTIONS[(index + delta) % OPTIONS.len()].0)
        }
        MenuAction::Confirm => match choice {
            TitleChoice::Start => {
                commands.run_schedule(StartGame);
                Screen::Title(choice)
            }
            TitleChoice::Load => Records::open(RecordMode::TitleLoad),
            TitleChoice::Settings => Screen::TitleSettings(Setting::Music),
            TitleChoice::Replay => {
                commands.trigger(OpenReplay);
                Screen::Title(choice)
            }
            TitleChoice::Exit => Screen::Exiting,
        },
        MenuAction::ToggleMenu => Screen::Title(choice),
    }
}

/// 玩家在标题菜单中确认「播放录像」，请求打开文件选择窗口。
#[derive(Event)]
pub struct OpenReplay;

#[derive(Component)]
pub(super) struct MenuRow {
    choice: TitleChoice,
    label: Entity,
}

#[derive(Component)]
pub(super) enum Panel {
    Menu,
    Settings,
}

pub(super) fn show_panel(screen: Res<Screen>, mut panels: Query<(&Panel, &mut Node)>) {
    for (panel, mut node) in &mut panels {
        node.display = match (panel, *screen) {
            (Panel::Menu, Screen::Title(_)) | (Panel::Settings, Screen::TitleSettings(_)) => {
                Display::Flex
            }
            _ => Display::None,
        };
    }
}

pub(super) fn spawn(mut commands: Commands, canvas: Res<GameCanvas>) {
    let root = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                padding: UiRect::top(px(140)),
                ..default()
            },
            TitleRoot,
            Pickable::IGNORE,
            ChildOf(canvas.root),
        ))
        .id();
    let settings = panel(&mut commands, root, Panel::Settings);
    commands.spawn((
        ChildOf(settings),
        SettingsRows,
        Pickable::IGNORE,
        Node {
            width: px(472),
            flex_direction: FlexDirection::Column,
            row_gap: px(12),
            margin: UiRect::vertical(px(14)),
            ..default()
        },
    ));
    label(
        &mut commands,
        settings,
        "↑ ↓ 选择    ← → 调整    Esc / X 返回",
        18.,
        96.,
        LIGHT,
    );
    let panel = panel(&mut commands, root, Panel::Menu);
    spawn_options(&mut commands, panel);
}

#[derive(Component)]
pub(super) struct SettingsRows;

pub(super) fn draw_settings(
    mut commands: Commands,
    screen: Res<Screen>,
    config: Res<player_config::PlayerConfig>,
    rows: Query<Entity, With<SettingsRows>>,
) -> Result {
    let Screen::TitleSettings(selected) = *screen else {
        return Ok(());
    };
    if !screen.is_changed() && !config.is_changed() {
        return Ok(());
    }
    let rows = rows.single()?;
    commands.entity(rows).despawn_children();
    player_settings::draw(
        &mut commands,
        rows,
        &config,
        Some(selected),
        player_settings::SettingsStyle {
            text: LIGHT,
            accent: GOLD,
            highlight: GOLD,
            selected_text: INK,
        },
    );
    Ok(())
}

fn panel(commands: &mut Commands, root: Entity, page: Panel) -> Entity {
    let (title, size, width, line) = match page {
        Panel::Menu => ("魔 塔", 50., 396., 278.),
        Panel::Settings => ("游戏设置", 36., 544., 472.),
    };
    let panel = commands
        .spawn((
            page,
            Node {
                width: px(width),
                border: UiRect::all(px(2)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            BorderColor::all(GOLD),
            BackgroundColor(INK),
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    label(commands, panel, title, size, 133., GOLD);
    commands.spawn((
        Node {
            width: px(line),
            height: px(1),
            margin: UiRect::bottom(px(19)),
            ..default()
        },
        BackgroundColor(GOLD.with_alpha(0.5)),
        Pickable::IGNORE,
        ChildOf(panel),
    ));

    panel
}

fn spawn_options(commands: &mut Commands, panel: Entity) {
    for (choice, text) in OPTIONS {
        let background = commands
            .spawn((
                Node {
                    width: px(278),
                    height: px(48),
                    margin: UiRect::bottom(px(10)),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(panel),
            ))
            .id();
        let label = label(commands, background, text, 24., 48., LIGHT);

        commands
            .entity(background)
            .insert(MenuRow { choice, label });
    }
    label(commands, panel, "↑ ↓ 选择    Enter 确认", 16., 85., LIGHT);
}

pub(super) fn highlight(
    screen: Res<Screen>,
    mut rows: Query<(&MenuRow, &mut BackgroundColor)>,
    mut labels: Query<&mut TextColor>,
) -> Result {
    let Screen::Title(selected) = *screen else {
        return Ok(());
    };
    for (row, mut background) in &mut rows {
        let active = row.choice == selected;
        background.0 = if active { GOLD } else { Color::NONE };
        labels.get_mut(row.label)?.0 = if active { INK } else { LIGHT };
    }
    Ok(())
}

fn label(
    commands: &mut Commands,
    parent: Entity,
    text: &str,
    size: f32,
    height: f32,
    color: Color,
) -> Entity {
    let container = commands
        .spawn((
            Node {
                height: px(height),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(parent),
        ))
        .id();
    commands
        .spawn((
            Text::new(text),
            TextFont {
                font_size: FontSize::Px(size),
                ..default()
            },
            TextColor(color),
            TextLayout::justify(Justify::Center),
            Pickable::IGNORE,
            ChildOf(container),
        ))
        .id()
}
