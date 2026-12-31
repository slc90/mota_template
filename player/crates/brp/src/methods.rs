use bevy::prelude::*;
use bevy_remote::{BrpError, BrpResult, error_codes::INVALID_PARAMS};
use player_lifecycle::{GameMenuChoice, Screen, TitleChoice};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Serialize, JsonSchema)]
pub(super) struct State {
    screen: Page,
    selected: Option<Selection>,
}

#[derive(Serialize, JsonSchema)]
enum Page {
    Title,
    TitleSettings,
    Opening,
    Playing,
    Characters,
    Replay,
    GameMenu,
    GameSettings,
    MonsterHandbook,
    DialogueBook,
    Items,
    Equipment,
    FloorSelect,
    Records,
    GameOver,
    Exiting,
}

#[derive(Serialize, JsonSchema)]
#[serde(untagged)]
enum Selection {
    Title(TitleChoice),
    Setting(player_lifecycle::Setting),
    GameMenu(GameMenuChoice),
    Entry(usize),
    Book(player_lifecycle::BookSelection),
    Item(player_lifecycle::ItemSelection),
    Equipment(player_lifecycle::EquipmentSelection),
    MapEntity(u64),
    Records(player_lifecycle::Records),
}

fn snapshot(screen: Screen) -> BrpResult {
    let (screen, selected) = match screen {
        Screen::Title(choice) => (Page::Title, Some(Selection::Title(choice))),
        Screen::TitleSettings(setting) => (Page::TitleSettings, Some(Selection::Setting(setting))),
        Screen::Opening => (Page::Opening, None),
        Screen::Playing => (Page::Playing, None),
        Screen::Characters(index) => (Page::Characters, Some(Selection::Entry(index))),
        Screen::Replay => (Page::Replay, None),
        Screen::GameMenu(choice) => (Page::GameMenu, choice.map(Selection::GameMenu)),
        Screen::GameSettings(setting) => (Page::GameSettings, Some(Selection::Setting(setting))),
        Screen::DialogueBook(pos) => (Page::DialogueBook, Some(Selection::Book(pos))),
        Screen::MonsterHandbook(index) => (Page::MonsterHandbook, Some(Selection::Entry(index))),
        Screen::Items(selection) if selection.focus == player_lifecycle::ItemFocus::Sidebar => (
            Page::GameMenu,
            Some(Selection::GameMenu(GameMenuChoice::Items)),
        ),
        Screen::Items(selection) => (Page::Items, Some(Selection::Item(selection))),
        Screen::Equipment(selection) => (Page::Equipment, Some(Selection::Equipment(selection))),
        Screen::FloorSelect(root) => (
            Page::FloorSelect,
            Some(Selection::MapEntity(root.to_bits())),
        ),
        Screen::Records(records) => (Page::Records, Some(Selection::Records(records))),
        Screen::GameOver => (Page::GameOver, None),
        Screen::Exiting => (Page::Exiting, None),
    };
    serde_json::to_value(State { screen, selected })
        .map_err(|error| BrpError::internal(error.to_string()))
}

pub(super) fn state(_: In<Option<Value>>, screen: Res<Screen>) -> BrpResult {
    snapshot(*screen)
}

#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct PressKey {
    key: Key,
}

#[derive(Deserialize, JsonSchema)]
enum Key {
    Digit0,
    Digit1,
    Digit2,
    Digit3,
    Digit4,
    Digit5,
    Digit6,
    Digit7,
    Digit8,
    Digit9,
    Backspace,
    ArrowLeft,
    ArrowRight,
    KeyA,
    ControlLeft,
    ControlRight,
    PageUp,
    PageDown,
    KeyZ,
    KeyU,
    KeyG,
    KeyQ,
    KeyE,
    ArrowUp,
    ArrowDown,
    Enter,
    Escape,
    KeyX,
}

pub(super) fn press_key(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    change(params, world, &[true, false])
}
pub(super) fn key_down(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    change(params, world, &[true])
}
pub(super) fn key_up(In(params): In<Option<Value>>, world: &mut World) -> BrpResult {
    change(params, world, &[false])
}
fn change(params: Option<Value>, world: &mut World, states: &[bool]) -> BrpResult {
    let PressKey { key } =
        serde_json::from_value(params.unwrap_or_default()).map_err(|error| BrpError {
            code: INVALID_PARAMS,
            message: error.to_string(),
            data: None,
        })?;
    let code = match key {
        Key::Digit0 => KeyCode::Digit0,
        Key::Digit1 => KeyCode::Digit1,
        Key::Digit2 => KeyCode::Digit2,
        Key::Digit3 => KeyCode::Digit3,
        Key::Digit4 => KeyCode::Digit4,
        Key::Digit5 => KeyCode::Digit5,
        Key::Digit6 => KeyCode::Digit6,
        Key::Digit7 => KeyCode::Digit7,
        Key::Digit8 => KeyCode::Digit8,
        Key::Digit9 => KeyCode::Digit9,
        Key::Backspace => KeyCode::Backspace,
        Key::ArrowLeft => KeyCode::ArrowLeft,
        Key::ArrowRight => KeyCode::ArrowRight,
        Key::KeyU => KeyCode::KeyU,
        Key::KeyG => KeyCode::KeyG,
        Key::KeyQ => KeyCode::KeyQ,
        Key::KeyE => KeyCode::KeyE,
        Key::KeyA => KeyCode::KeyA,
        Key::ControlLeft => KeyCode::ControlLeft,
        Key::ControlRight => KeyCode::ControlRight,
        Key::PageUp => KeyCode::PageUp,
        Key::PageDown => KeyCode::PageDown,
        Key::KeyZ => KeyCode::KeyZ,
        Key::ArrowUp => KeyCode::ArrowUp,
        Key::ArrowDown => KeyCode::ArrowDown,
        Key::Enter => KeyCode::Enter,
        Key::Escape => KeyCode::Escape,
        Key::KeyX => KeyCode::KeyX,
    };
    for &pressed in states {
        player_keyboard::change_key(world, code, pressed);
    }
    snapshot(*world.resource::<Screen>())
}
