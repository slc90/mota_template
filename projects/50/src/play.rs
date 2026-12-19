//! The GUI, recordings, and walkthrough tests all use this action boundary.
use crate::{
    combat, events,
    model::{Data, State},
    movement,
};
use mota_sim::chronicle::BoundedChronicle;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub type History = BoundedChronicle<State, Action, 24_576>;
const SIGNATURE: &str = "tower50/51-ver3/8584c2a75666/1";

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub enum Action {
    Up,
    Left,
    Down,
    Right,
    Turn,
    Choose(u16),
    Direct(u8, u8),
    Fly(u8),
    Use(String),
    Shortcut(String),
    About,
}

impl Action {
    pub fn direction(&self) -> Option<&'static str> {
        match self {
            Self::Up => Some("up"),
            Self::Left => Some("left"),
            Self::Down => Some("down"),
            Self::Right => Some("right"),
            _ => None,
        }
    }
    pub fn step(dir: &str) -> Option<Self> {
        match dir {
            "up" => Some(Self::Up),
            "left" => Some(Self::Left),
            "down" => Some(Self::Down),
            "right" => Some(Self::Right),
            _ => None,
        }
    }
}

pub fn start(d: &Data) -> State {
    let mut s = State::new(d);
    let (x, y) = s.pos();
    events::push(&mut s, &d.floors[1]["eachArrive"], x, y);
    events::push(&mut s, &d.floors[1]["firstArrive"], x, y);
    events::push(&mut s, &d.meta["firstData"]["startText"], x, y);
    events::run(&mut s, d);
    s
}

fn common(s: &mut State, d: &Data, name: &str) {
    events::common(s, d, name, vec![], s.x, s.y);
}

/// A record contains actions only. Do not accept an arbitrary map, stat edit,
/// script name, item grant or teleport from a dropped file.
pub fn advance(before: &State, d: &Data, action: &Action) -> Result<State, String> {
    if before.end.is_some() {
        return Err("本局已结束".into());
    }
    let mut s = before.clone();
    s.script.scene = Default::default();
    s.tip.clear();
    s.cue.clear();
    if let Some(prompt) = &before.prompt {
        let Action::Choose(i) = *action else {
            return Err("请先完成对话".into());
        };
        if i as usize >= prompt.choices.len().max(1) {
            return Err("没有这个选项".into());
        }
        events::choose(&mut s, d, i as usize);
        return Ok(s);
    }
    match action {
        Action::Choose(_) => return Err("当前没有选项".into()),
        Action::Turn => {
            s.dir = match s.dir.as_str() {
                "down" => "left",
                "left" => "up",
                "up" => "right",
                _ => "down",
            }
            .into();
        }
        Action::Shortcut(id) => {
            if !matches!(
                id.as_str(),
                "pickaxe" | "bomb" | "hammer" | "icePickaxe" | "earthquake" | "upFly" | "downFly"
            ) || s.item(id) <= 0
                || !combat::use_shortcut(&mut s, d, id)
            {
                return Err(if s.tip.is_empty() {
                    "当前不能使用该道具".into()
                } else {
                    s.tip
                });
            }
        }
        Action::Use(id) => {
            if s.item(id) <= 0 || d.items[id].is_null() {
                return Err("尚未获得该道具".into());
            }
            match id.as_str() {
                "wand" => common(&mut s, d, "记事本"),
                "I300" => common(&mut s, d, "游戏说明"),
                _ => {
                    if !combat::use_item(&mut s, d, id) {
                        return Err(if s.tip.is_empty() {
                            "当前不能使用该道具".into()
                        } else {
                            s.tip
                        });
                    }
                }
            }
        }
        Action::About => common(&mut s, d, "关于游戏"),
        Action::Direct(x, y) => {
            let pos = (i32::from(*x), i32::from(*y));
            if !movement::can_direct(&s, d, pos.0, pos.1) {
                return Err("无法瞬间移动到这里".into());
            }
            (s.x, s.y) = pos;
        }
        Action::Fly(f) => {
            if !movement::flights(&s, d).contains(&(*f as usize)) {
                return Err("楼传无法到达这一层".into());
            }
            movement::fly(&mut s, d, *f as usize);
        }
        _ => movement::step(&mut s, d, action.direction().ok_or("无效移动")?),
    }
    events::run(&mut s, d);
    if (action.direction().is_some() || matches!(action, Action::Direct(..)))
        && s.f == before.f
        && s.pos() != before.pos()
    {
        crate::automatic::resolve(&mut s, d);
    }
    Ok(s)
}

pub fn click(s: &State, d: &Data, x: i32, y: i32) -> Option<Vec<Action>> {
    movement::route(s, d, x, y)
}

pub fn encode(history: &History, single: bool) -> Result<String, String> {
    history.encode(SIGNATURE, single)
}

pub fn decode(d: &Data, text: &str) -> Result<History, String> {
    History::decode(start(d), SIGNATURE, text, |state, action| {
        advance(state, d, action)
    })
}

pub fn read(d: &Data, path: &Path) -> Result<History, String> {
    use std::{fs::File, io::Read};
    let mut text = String::new();
    let file = File::open(path).map_err(|e| format!("无法打开存档：{e}"))?;
    file.take(1024 * 1024 + 1)
        .read_to_string(&mut text)
        .map_err(|e| format!("存档读取错误：{e}"))?;
    decode(d, &text)
}

pub fn write(history: &History, path: &Path, single: bool) -> Result<(), String> {
    use std::fs;
    let text = encode(history, single)?;
    if let Some(parent) = path.parent().filter(|dir| !dir.as_os_str().is_empty()) {
        fs::create_dir_all(parent).map_err(|e| format!("无法创建存档目录：{e}"))?;
    }
    let tmp = path.with_added_extension("tmp");
    fs::write(&tmp, text)
        .and_then(|_| fs::rename(&tmp, path))
        .map_err(|e| format!("存档写入失败：{e}"))
}
