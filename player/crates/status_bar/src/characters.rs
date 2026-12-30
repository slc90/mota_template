use bevy::prelude::*;
use mota_characters::{CharacterDefinition, Hero, Joined};
use mota_dialogue::DialogueQueue;
use mota_map_index::InstanceHandle;
use mota_travel::PendingTravel;
use player_keyboard::KeyChange;
use player_lifecycle::Screen;
use player_window::GameCanvas;

type Roster<'w, 's> = Query<
    'w,
    's,
    (
        &'static InstanceHandle,
        &'static CharacterDefinition,
        Has<Hero>,
    ),
    With<Joined>,
>;

// 使用布局次序，避免角色换层或更换操控权导致列表重排。
fn entries<'a>(roster: &'a Roster) -> Vec<(InstanceHandle, &'a CharacterDefinition, bool)> {
    let mut entries: Vec<_> = roster
        .iter()
        .map(|(&id, role, active)| (id, role, active))
        .collect();
    entries.sort_by_key(|(id, _, _)| (id.map.0, id.ordinal));
    entries
}

pub(super) fn input(
    key: Res<KeyChange>,
    mut screen: ResMut<Screen>,
    roster: Roster,
    dialogue: Option<Res<DialogueQueue>>,
    travel: Option<Res<PendingTravel>>,
    mut commands: Commands,
) {
    if !key.pressed {
        return;
    }
    match key.screen {
        Screen::Playing if key.key == KeyCode::KeyU => {
            if let (Some(control), Some(dialogue), Some(travel)) = (key.control, dialogue, travel)
                && mota_movement::can_act(control, &dialogue, &travel)
                && let Some(index) = entries(&roster).iter().position(|entry| entry.2)
            {
                *screen = Screen::Characters(index);
            }
        }
        Screen::Characters(index) => {
            let list = entries(&roster);
            let next = match key.key {
                KeyCode::Escape | KeyCode::KeyX => {
                    *screen = Screen::Playing;
                    return;
                }
                KeyCode::Enter => {
                    let target = list[index].0;
                    commands.queue(move |world: &mut World| -> Result {
                        mota_game_world::switch_hero(world, target)?;
                        world.insert_resource(Screen::Playing);
                        Ok(())
                    });
                    return;
                }
                KeyCode::ArrowLeft if index % 2 == 1 => index - 1,
                KeyCode::ArrowRight if index % 2 == 0 && index + 1 < list.len() => index + 1,
                KeyCode::ArrowUp if index >= 2 => index - 2,
                KeyCode::ArrowDown if index + 2 < list.len() => index + 2,
                _ => return,
            };
            *screen = Screen::Characters(next);
        }
        _ => {}
    }
}

#[derive(Component)]
pub(super) struct CharacterWindow;

pub(super) fn show(
    mut commands: Commands,
    screen: Res<Screen>,
    canvas: Res<GameCanvas>,
    images: Res<mota_image::LoadedImages>,
    roster: Roster,
    windows: Query<Entity, With<CharacterWindow>>,
) -> Result {
    if !screen.is_changed() {
        return Ok(());
    }
    for window in &windows {
        commands.entity(window).despawn();
    }
    let Screen::Characters(selected) = *screen else {
        return Ok(());
    };
    let gold = Color::srgb_u8(255, 214, 129);
    let backdrop = commands
        .spawn((
            ChildOf(canvas.root),
            CharacterWindow,
            GlobalZIndex(100),
            Pickable::IGNORE,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(Color::BLACK.with_alpha(0.45)),
        ))
        .id();
    let panel = commands
        .spawn((
            ChildOf(backdrop),
            Node {
                width: px(600),
                padding: UiRect::all(px(20)),
                flex_wrap: FlexWrap::Wrap,
                border: UiRect::all(px(2)),
                ..default()
            },
            BackgroundColor(Color::srgb_u8(17, 24, 48)),
            BorderColor::all(gold),
        ))
        .id();
    for (index, (_, definition, _)) in entries(&roster).into_iter().enumerate() {
        let selected = index == selected;
        let image = images
            .image(definition.image)
            .ok_or("角色正面图未加载")?
            .clone();
        let row = commands
            .spawn((
                ChildOf(panel),
                Node {
                    width: percent(50),
                    height: px(100),
                    column_gap: px(24),
                    padding: UiRect::horizontal(px(24)),
                    align_items: AlignItems::Center,
                    border: UiRect::all(px(2)),
                    ..default()
                },
                BorderColor::all(if selected { gold } else { Color::NONE }),
                BackgroundColor(if selected {
                    Color::srgb_u8(50, 66, 102)
                } else {
                    Color::NONE
                }),
            ))
            .id();
        commands.spawn((
            ChildOf(row),
            ImageNode::new(image),
            Node {
                width: px(64),
                ..default()
            },
        ));
        commands.spawn((
            ChildOf(row),
            crate::status::label(
                definition.image.name,
                if selected { gold } else { Color::WHITE },
            ),
        ));
    }
    Ok(())
}
