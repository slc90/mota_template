mod stage;

use bevy::{picking::cursor::EntityCursor, prelude::*, window::SystemCursorIcon};
use mota_animation::Playback;
use mota_image::LoadedImages;
use viewer_widgets as ui;

#[derive(Component)]
pub(super) struct Player {
    playback: Playback,
    frames: Vec<Entity>,
    cards: Vec<Entity>,
    toggle: Entity,
    caption: Entity,
    displayed: Option<(usize, bool)>,
}

#[derive(Clone, Copy)]
enum Control {
    Toggle,
    Restart,
    Previous,
    Next,
    Seek(usize),
}

fn bind(c: &mut Commands, button: Entity, player: Entity, control: Control) {
    c.entity(button).observe(
        move |e: On<PointerClick>, mut players: Query<&mut Player>| {
            if e.button != PointerButton::Primary {
                return;
            }
            let Ok(mut player) = players.get_mut(player) else {
                return;
            };
            let playback = &mut player.playback;
            let count = playback.frames().len();
            match control {
                Control::Toggle if playback.is_playing() => playback.pause(),
                Control::Toggle => playback.play(),
                Control::Restart => playback.restart(),
                Control::Previous => {
                    playback.seek(playback.index().checked_sub(1).unwrap_or(count - 1))
                }
                Control::Next => playback.seek((playback.index() + 1) % count),
                Control::Seek(index) => playback.seek(index),
            }
        },
    );
}

pub(super) fn mount(
    c: &mut Commands,
    header: Entity,
    playback: Playback,
    cards: Vec<Entity>,
    loaded: &LoadedImages,
    images: &Assets<Image>,
) {
    let player = c
        .spawn((
            Name::new("AnimationPreview"),
            ChildOf(header),
            Node {
                flex_direction: FlexDirection::Column,
                min_height: px(0),
                row_gap: px(8),
                ..default()
            },
        ))
        .id();
    let Some(frames) = stage::mount(c, player, &playback, loaded, images) else {
        ui::text(c, player, "动画图片或图集帧不可用", 16., ui::MUTED);
        return;
    };
    let bar = c
        .spawn((
            ChildOf(player),
            Node {
                column_gap: px(8),
                row_gap: px(6),
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.,
                align_items: AlignItems::Center,
                ..default()
            },
        ))
        .id();
    let toggle = ui::button(c, bar, "ToggleAnimation", ui::SELECTED);
    bind(c, toggle, player, Control::Toggle);
    let toggle = ui::text(c, toggle, "暂停", 16., ui::INK);
    for (label, control) in [
        ("重新播放", Control::Restart),
        ("上一帧", Control::Previous),
        ("下一帧", Control::Next),
    ] {
        let button = ui::button(c, bar, label, ui::TILE);
        ui::text(c, button, label, 16., ui::INK);
        bind(c, button, player, control);
    }
    let caption = ui::text(c, bar, "", 16., ui::BLUE);
    for (index, &card) in cards.iter().enumerate() {
        c.entity(card)
            .insert(EntityCursor::System(SystemCursorIcon::Pointer));
        bind(c, card, player, Control::Seek(index));
    }
    c.entity(player).insert(Player {
        playback,
        frames,
        cards,
        toggle,
        caption,
        displayed: None,
    });
}

pub(super) fn update(
    time: Res<Time<Real>>,
    mut players: Query<(&mut Player, &ComputedNode)>,
    mut nodes: Query<&mut Node>,
    mut backgrounds: Query<&mut BackgroundColor>,
    mut labels: Query<&mut Text>,
) -> Result {
    for (mut player, computed) in &mut players {
        // 隐藏工作区时冻结进度。初次布局前先绘制第一帧。
        if computed.size().min_element() > 0. && player.playback.is_playing() {
            player.playback.advance(time.delta());
        }
        let index = player.playback.index();
        let playing = player.playback.is_playing();
        if player.displayed == Some((index, playing)) {
            continue;
        }
        if let Some((old, _)) = player.displayed {
            nodes.get_mut(player.frames[old])?.display = Display::None;
            backgrounds.get_mut(player.cards[old])?.0 = ui::TILE;
        }
        nodes.get_mut(player.frames[index])?.display = Display::Flex;
        backgrounds.get_mut(player.cards[index])?.0 = ui::SELECTED;
        labels.get_mut(player.caption)?.0 =
            format!("第 {} / {} 帧", index + 1, player.frames.len());
        labels.get_mut(player.toggle)?.0 = if playing { "暂停" } else { "播放" }.into();
        player.displayed = Some((index, playing));
    }
    Ok(())
}
