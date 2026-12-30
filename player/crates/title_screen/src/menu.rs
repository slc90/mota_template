use crate::plugin::TitleRoot;
use bevy::{prelude::*, text::FontSize};
use player_keyboard::MenuAction;
use player_lifecycle::{RecordMode, Records, Screen, StartGame, TitleChoice};
use player_window::GameCanvas;

const GOLD: Color = Color::srgb_u8(255, 214, 129);
const INK: Color = Color::srgb_u8(15, 20, 36);
const LIGHT: Color = Color::srgb_u8(215, 222, 239);

const OPTIONS: [(TitleChoice, &str); 3] = [
    (TitleChoice::Start, "开始游戏"),
    (TitleChoice::Load, "读档"),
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
            TitleChoice::Exit => Screen::Exiting,
        },
        MenuAction::ToggleMenu => Screen::Title(choice),
    }
}

/// 标题界面的录像入口，独立于方向键选择的菜单项。
#[derive(Component)]
pub struct OpenReplay;

#[derive(Component)]
pub(super) struct MenuRow {
    choice: TitleChoice,
    label: Entity,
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
    let panel = commands
        .spawn((
            Node {
                width: px(396),
                height: px(416),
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
    label(&mut commands, panel, "魔 塔", 50., 133., GOLD);
    commands.spawn((
        Node {
            width: px(278),
            height: px(1),
            margin: UiRect::bottom(px(19)),
            ..default()
        },
        BackgroundColor(GOLD.with_alpha(0.5)),
        Pickable::IGNORE,
        ChildOf(panel),
    ));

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
        let label = label(&mut commands, background, text, 24., 48., LIGHT);

        commands
            .entity(background)
            .insert(MenuRow { choice, label });
    }
    let replay = commands
        .spawn((
            OpenReplay,
            bevy::picking::hover::Hovered::default(),
            Name::new("OpenReplay"),
            ChildOf(root),
            Node {
                position_type: PositionType::Absolute,
                bottom: px(108),
                width: px(236),
                height: px(56),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px(1)),
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BorderColor::all(GOLD),
            BackgroundColor(INK),
        ))
        .id();
    label(&mut commands, replay, "播放录像", 22., 50., GOLD);
    label(
        &mut commands,
        panel,
        "↑ ↓ 选择    Enter 确认",
        16.,
        85.,
        LIGHT,
    );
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
