use crate::playback::{ButtonAction, Playback};
use bevy::{picking::hover::Hovered, prelude::*, text::FontSize};
use mota_game_world::Route;
use player_window::GameCanvas;

const GOLD: Color = Color::srgb_u8(255, 214, 129);
const INK: Color = Color::srgb_u8(15, 20, 36);
const LIGHT: Color = Color::srgb_u8(210, 223, 249);
const NORMAL: Color = Color::srgb_u8(41, 55, 88);
const HOVER: Color = Color::srgb_u8(65, 84, 125);

#[derive(Component)]
pub(super) struct Panel;

#[derive(Component)]
pub(super) struct Track;

#[derive(Component)]
pub(super) struct Rail;

#[derive(Component)]
pub(super) struct Fill;

#[derive(Component)]
pub(super) enum Caption {
    Progress,
    Toggle,
    Speed,
}

fn label(value: &str, size: f32, color: Color) -> impl Bundle {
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

fn row(world: &mut World, panel: Entity) -> Entity {
    world
        .spawn((
            ChildOf(panel),
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
        ))
        .id()
}

fn button(world: &mut World, row: Entity, action: ButtonAction, title: &str, width: f32) -> Entity {
    let primary = matches!(action, ButtonAction::Toggle);
    let id = world
        .spawn((
            Hovered::default(),
            action,
            ChildOf(row),
            Node {
                width: px(width),
                height: px(44),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(if primary { GOLD } else { NORMAL }),
        ))
        .id();
    world
        .spawn((
            ChildOf(id),
            label(title, 19., if primary { INK } else { LIGHT }),
        ))
        .id()
}

pub(super) fn spawn(world: &mut World) {
    let parent = world.resource::<GameCanvas>().root;
    let panel = world
        .spawn((
            Panel,
            Name::new("ReplayControls"),
            BackgroundColor(Color::srgba_u8(15, 20, 36, 237)),
            ChildOf(parent),
            ZIndex(3),
            Node {
                position_type: PositionType::Absolute,
                left: px(20),
                bottom: px(22),
                width: px(278),
                height: px(200),
                border: UiRect::top(px(1)),
                padding: UiRect::top(px(16)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BorderColor::all(GOLD.with_alpha(0.55)),
        ))
        .id();
    let header = row(world, panel);
    world.spawn((ChildOf(header), label("录像回放", 20., GOLD)));
    world.spawn((ChildOf(header), Caption::Progress, label("", 19., LIGHT)));
    let track = world
        .spawn((
            Track,
            ChildOf(panel),
            Node {
                // 两端都留出半个滑块的命中范围，长录像也能直接点到首尾。
                padding: UiRect::horizontal(px(8)),
                height: px(36),
                width: percent(100),
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    let rail = world
        .spawn((
            Rail,
            ChildOf(track),
            Pickable::IGNORE,
            Node {
                width: percent(100),
                height: px(6),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px(3)),
                ..default()
            },
            BackgroundColor(NORMAL),
        ))
        .id();
    let fill = world
        .spawn((
            ChildOf(rail),
            Fill,
            Pickable::IGNORE,
            Node {
                height: percent(100),
                width: px(0),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(GOLD),
        ))
        .id();
    world.spawn((
        ChildOf(fill),
        Pickable::IGNORE,
        Node {
            position_type: PositionType::Absolute,
            right: px(-8),
            width: px(16),
            height: px(16),
            border_radius: BorderRadius::all(px(8)),
            ..default()
        },
        BackgroundColor(GOLD),
    ));
    let controls = row(world, panel);
    button(world, controls, ButtonAction::Previous, "上一步", 85.);
    let main = button(world, controls, ButtonAction::Toggle, "", 88.);
    world.entity_mut(main).insert(Caption::Toggle);
    button(world, controls, ButtonAction::Next, "下一步", 85.);
    let options = row(world, panel);
    let speed = button(world, options, ButtonAction::Speed, "", 132.);
    world.entity_mut(speed).insert(Caption::Speed);
    button(world, options, ButtonAction::Close, "返回标题", 136.);
}

pub(super) fn input(
    mut playback: ResMut<Playback>,
    route: Res<Route>,
    mut clicks: MessageReader<PointerClick>,
    mut drags: MessageReader<PointerDrag>,
    mut ends: MessageReader<PointerDragEnd>,
    buttons: Query<&ButtonAction>,
    track: Single<Entity, With<Track>>,
    rail: Single<(&ComputedNode, &UiGlobalTransform), With<Rail>>,
    mut commands: Commands,
) {
    let id = *track;
    let (node, transform) = *rail;
    let target = |pos: Vec2| {
        let physical = pos / node.inverse_scale_factor();
        let offset = node.normalize_point(*transform, physical)?;
        Some(((offset.x + 0.5).clamp(0., 1.) * route.total() as f32).round() as usize)
    };
    for click in clicks.read().filter(|e| e.button == PointerButton::Primary) {
        if click.entity == id {
            playback.seek = target(click.pointer.position);
        } else if let Ok(&action) = buttons.get(click.entity) {
            if matches!(action, ButtonAction::Close) {
                commands.queue(crate::plugin::close);
                return;
            }
            playback.click(action, &route);
        }
    }
    for drag in drags
        .read()
        .filter(|e| e.entity == id && e.button == PointerButton::Primary)
    {
        playback.dragging = true;
        playback.seek = target(drag.pointer.position);
    }
    for end in ends
        .read()
        .filter(|e| e.entity == id && e.button == PointerButton::Primary)
    {
        playback.dragging = false;
        playback.seek = target(end.pointer.position);
    }
}

pub(super) fn sync(
    playback: Res<Playback>,
    route: Res<Route>,
    mut captions: Query<(&Caption, &mut Text)>,
    mut buttons: Query<(&ButtonAction, &Hovered, &mut BackgroundColor)>,
    mut fill: Single<&mut Node, With<Fill>>,
) {
    let n = route.completed();
    let total = route.total();
    let progress = percent(100. * n as f32 / total.max(1) as f32);
    if fill.width != progress {
        fill.width = progress;
    }
    for (caption, mut text) in &mut captions {
        let value = match caption {
            Caption::Progress => format!("{n} / {total}"),
            Caption::Speed => format!("倍速  {}×", playback.speed()),
            Caption::Toggle if n == total => "重播".into(),
            Caption::Toggle if playback.paused => "播放".into(),
            Caption::Toggle => "暂停".into(),
        };
        text.set_if_neq(Text::new(value));
    }
    for (action, interaction, mut color) in &mut buttons {
        let active = interaction.0;
        let background = match action {
            ButtonAction::Toggle if active => Color::srgb_u8(255, 233, 185),
            ButtonAction::Toggle => GOLD,
            ButtonAction::Previous | ButtonAction::Next if !playback.paused => INK,
            _ if active => HOVER,
            _ => NORMAL,
        };
        color.set_if_neq(BackgroundColor(background));
    }
}
