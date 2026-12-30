use bevy::prelude::*;
use mota_game_world::{SaveDirectory, SavedGame, Snapshot};
use mota_map_index::CurrentMap;
use player_keyboard::KeyChange;
use player_lifecycle::{
    GameMenuChoice, Headless, Prompt, RecordMode, Records, Screen, SlotState, TitleChoice,
};
use std::io;

const SLOTS: u16 = 1000;

#[derive(Resource, Default)]
pub(super) struct Selection {
    last_used: Option<u16>,
    latest: Option<u16>,
    slot: Option<u16>,
    pub saved: Option<SavedGame>,
    pub error: String,
}

// 同一按键处理结束前完成选档。弹出确认框或移动按钮时复用原来的记录。
pub(super) fn select(
    mut screen: ResMut<Screen>,
    dir: Res<SaveDirectory>,
    mut selection: ResMut<Selection>,
) {
    let Screen::Records(mut page) = *screen else {
        if selection.slot.is_some() {
            selection.slot = None;
            selection.saved = None;
        }
        return;
    };
    if selection.slot.is_none() {
        selection.latest = match dir.latest(SLOTS) {
            Ok(latest) => latest,
            Err(error) => {
                tracing::error!(%error, "无法查找最近的存档");
                None
            }
        };
        page.slot = match page.mode {
            RecordMode::Save => selection.last_used,
            _ => selection.latest,
        }
        .unwrap_or(1);
    }
    if selection.slot == Some(page.slot) {
        return;
    }
    selection.slot = Some(page.slot);
    selection.saved = None;
    page.state = match dir.read(page.slot) {
        Ok(Some(saved)) => {
            selection.saved = Some(saved);
            SlotState::Saved
        }
        Ok(None) if selection.latest.is_none() => SlotState::NoSaves,
        Ok(None) => SlotState::Empty,
        Err(error) => {
            tracing::error!(slot = page.slot, %error, "无法预览存档");
            SlotState::Unreadable
        }
    };
    screen.set_if_neq(Screen::Records(page));
}

pub(super) fn handle(world: &mut World) {
    let key = *world.resource::<KeyChange>();
    let Screen::Records(mut page) = key.screen else {
        return;
    };
    let cancel = matches!(key.key, KeyCode::KeyX | KeyCode::Escape);
    let next = match page.prompt {
        Prompt::Failure => {
            if cancel || key.key == KeyCode::Enter {
                page.prompt = Prompt::None;
            }
            Screen::Records(page)
        }
        Prompt::Confirm { accept } => {
            match key.key {
                KeyCode::ArrowLeft | KeyCode::ArrowRight => {
                    page.prompt = Prompt::Confirm { accept: !accept }
                }
                KeyCode::Enter if accept => return execute(world, page),
                KeyCode::Enter | KeyCode::KeyX | KeyCode::Escape => page.prompt = Prompt::None,
                _ => {}
            }
            Screen::Records(page)
        }
        Prompt::None if cancel => match page.mode {
            RecordMode::Save => Screen::GameMenu(Some(GameMenuChoice::Save)),
            RecordMode::Load => Screen::GameMenu(Some(GameMenuChoice::Load)),
            RecordMode::TitleLoad => Screen::Title(TitleChoice::Load),
        },
        Prompt::None if key.key == KeyCode::Enter => {
            let occupied = matches!(page.state, SlotState::Saved | SlotState::Unreadable);
            if page.mode != RecordMode::Save && !occupied {
                return;
            }
            if page.mode == RecordMode::TitleLoad || !occupied {
                return execute(world, page);
            }
            page.prompt = Prompt::Confirm { accept: false };
            Screen::Records(page)
        }
        Prompt::None => {
            let delta = match key.key {
                KeyCode::ArrowUp => -1,
                KeyCode::ArrowDown => 1,
                KeyCode::ArrowLeft => -10,
                KeyCode::ArrowRight => 10,
                _ => return,
            };
            page.slot = (i32::from(page.slot) - 1 + delta).rem_euclid(i32::from(SLOTS)) as u16 + 1;
            Screen::Records(page)
        }
    };
    world.resource_mut::<Screen>().set_if_neq(next);
}

fn execute(world: &mut World, mut page: Records) {
    let slot = page.slot;
    let result = if page.mode == RecordMode::Save {
        save(world, slot)
    } else {
        load(world, slot)
    };
    let next = match result {
        Ok(()) => {
            world.resource_mut::<Selection>().last_used = Some(slot);
            Screen::Playing
        }
        Err(Failure::File(reason)) => {
            world.resource_mut::<Selection>().error = reason;
            page.prompt = Prompt::Failure;
            Screen::Records(page)
        }
        Err(Failure::Restore) => Screen::Exiting,
    };
    world.insert_resource(next);
}

enum Failure {
    File(String),
    Restore,
}

fn file_error(slot: u16, operation: &str, error: io::Error) -> Failure {
    tracing::error!(slot, %error, operation, "存档文件操作失败");
    let reason = match error.kind() {
        io::ErrorKind::InvalidData => "存档内容无法解析".to_owned(),
        io::ErrorKind::NotFound => "找不到存档文件".to_owned(),
        io::ErrorKind::PermissionDenied => "没有访问存档的权限".to_owned(),
        io::ErrorKind::StorageFull => "磁盘空间不足".to_owned(),
        _ => error.to_string(),
    };
    Failure::File(format!("{reason}，无法{operation}。"))
}

fn save(world: &mut World, slot: u16) -> std::result::Result<(), Failure> {
    let snapshot = Snapshot::capture(world).map_err(|error| {
        tracing::error!(slot, %error, "无法采集游戏进度");
        Failure::File("无法保存当前游戏进度。".to_owned())
    })?;
    world
        .resource::<SaveDirectory>()
        .write(slot, snapshot)
        .map_err(|e| file_error(slot, "保存", e))?;
    tracing::info!(slot, "存档完成");
    Ok(())
}

fn load(world: &mut World, slot: u16) -> std::result::Result<(), Failure> {
    let saved = world
        .resource::<SaveDirectory>()
        .read(slot)
        .and_then(|record| record.ok_or_else(|| io::ErrorKind::NotFound.into()))
        .map_err(|e| file_error(slot, "读取", e))?;
    let restored = saved.snapshot.restore(world).and_then(|()| {
        if !world.contains_resource::<Headless>() {
            let root = world.resource::<CurrentMap>().0;
            mota_map_render::show_map(world, root)?;
        }
        Ok(())
    });
    restored.map_err(|error| {
        tracing::error!(slot, %error, "恢复游戏失败，退出 Player");
        Failure::Restore
    })?;
    tracing::info!(slot, "读档完成");
    Ok(())
}
