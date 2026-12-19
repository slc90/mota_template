//! Desktop controller. Transient UI, motion and audio never become game rules.
use crate::{
    dialog,
    model::{Data, State},
    movement,
    play::{self, Action, History},
    visual::{self, MAP_X, MAP_Y, Visual},
};
use bevy::prelude::{KeyCode, Resource};
use mota::{canvas::Desktop, paint::Art};
use std::{
    collections::VecDeque,
    path::{Path, PathBuf},
};

mod cursor;
mod files;
mod motion;
mod panels;
mod statistics;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum Panel {
    #[default]
    None,
    Settings,
    Keyboard,
    AboutKeys,
    KeyGuide,
    Cursor,
    Stats,
    Save,
    Load,
    Records,
    Timeline,
    Fly,
    Browse,
    Book,
    Monster,
    Home,
    Restart,
    Quit,
    End,
    Overwrite,
}

#[derive(Resource)]
pub struct Game {
    root: PathBuf,
    d: Data,
    v: Visual,
    h: History,
    zoom: u32,
    title: bool,
    panel: Panel,
    cursor: usize,
    selected: Option<String>,
    floors: Vec<usize>,
    statistics: Vec<String>,
    marked: std::collections::BTreeSet<usize>,
    map_cursor: Option<(i32, i32)>,
    slots: Vec<files::Slot>,
    slot: usize,
    records: Vec<PathBuf>,
    click_direct: bool,
    pending: VecDeque<Action>,
    motion: (i32, i32),
    animation: f32,
    scene_elapsed: Option<f32>,
    effect: Option<motion::Effect>,
    audio: bool,
    cue: String,
    toast: String,
    toast_time: f32,
    playing: bool,
    // Merely watching or scrubbing a recording must not replace the player's autosave.
    watching: bool,
    rate: usize,
    delay: f32,
    dirty: bool,
    save_delay: f32,
    quit: bool,
    smoke: Option<f32>,
}

const STEP_TIME: f32 = 0.10;
const RATES: [f32; 5] = [0.5, 1., 2., 4., 10.];

impl Game {
    pub fn new(root: PathBuf, d: Data, v: Visual, zoom: u32, audio: bool) -> Self {
        let h = History::new(play::start(&d));
        Self {
            root,
            d,
            v,
            h,
            zoom,
            title: true,
            panel: Panel::None,
            cursor: 0,
            selected: None,
            floors: vec![],
            statistics: vec![],
            marked: Default::default(),
            map_cursor: None,
            slots: vec![],
            slot: 0,
            records: vec![],
            click_direct: true,
            pending: VecDeque::new(),
            motion: (0, 0),
            animation: 0.,
            scene_elapsed: None,
            effect: None,
            audio,
            cue: String::new(),
            toast: String::new(),
            toast_time: 0.,
            playing: false,
            watching: false,
            rate: 1,
            delay: 0.,
            dirty: false,
            save_delay: 0.,
            quit: false,
            smoke: None,
        }
    }
    pub fn smoke(&mut self) {
        self.smoke = Some(1.);
    }
    pub fn preview(&mut self, h: History) {
        self.flush();
        self.watching = false;
        self.marked.clear();
        self.map_cursor = None;
        self.h = h;
        self.title = false;
        self.rest(false);
    }
    pub fn watch(&mut self, h: History) {
        self.preview(h);
        self.h.seek(0);
        self.resume();
        self.delay = 1.5;
        self.playing = true;
        self.watching = true;
    }
    fn rest(&mut self, show_notice: bool) {
        self.panel = if self.h.state().end.is_some() {
            Panel::End
        } else {
            Panel::None
        };
        self.pending.clear();
        self.selected = None;
        self.cursor = 0;
        self.animation = 0.;
        self.scene_elapsed = None;
        self.effect = None;
        self.playing = false;
        self.toast.clear();
        self.toast_time = 0.;
        self.cue.clear();
        if show_notice {
            self.feedback();
        }
    }
    fn start(&mut self) {
        self.flush();
        self.watching = false;
        self.marked.clear();
        self.map_cursor = None;
        self.h = History::new(play::start(&self.d));
        self.title = false;
        self.rest(true);
    }
    fn message(&mut self, text: impl Into<String>) {
        self.toast = text.into();
        self.toast_time = 2.2;
    }
    fn feedback(&mut self) {
        let s = self.h.state();
        let scene = &s.script.scene;
        self.scene_elapsed = (scene.duration() > 0.).then_some(0.);
        self.effect = None;
        if self.scene_elapsed.is_some() {
            self.cue = scene.cue(-1., 0.).unwrap_or_default();
            self.animation = 0.;
        } else {
            self.effect = motion::Effect::for_step(&self.h, &self.d);
            self.cue = s.cue.clone();
        }
        if !s.tip.is_empty() {
            self.message(s.tip.clone());
        }
    }
    fn perform(&mut self, action: Action) -> bool {
        let before = self.h.state();
        let next = match play::advance(before, &self.d, &action) {
            Ok(s) => s,
            Err(err) => {
                self.message(err);
                self.pending.clear();
                return false;
            }
        };
        if next == *before {
            self.feedback();
            self.pending.clear();
            return false;
        }
        let delta = (before.x - next.x, before.y - next.y);
        let transition = before.f != next.f || next.prompt.is_some() || next.end.is_some();
        let moved = action.direction().is_some() && delta.0.abs() + delta.1.abs() == 1;
        if transition || (!moved && !matches!(action, Action::Direct(..))) {
            self.pending.clear();
        }
        if let Err(e) = self.h.try_push(action, next) {
            self.message(e);
            self.pending.clear();
            return false;
        }
        self.animation = if moved && !transition { STEP_TIME } else { 0. };
        self.motion = delta;
        self.cursor = 0;
        self.selected = None;
        self.feedback();
        if self.h.state().end.is_some() {
            self.panel = Panel::End;
        }
        self.watching = false;
        self.dirty = true;
        if transition {
            self.save_delay = 0.2;
        }
        true
    }
    fn follow(&mut self) {
        if let Some(a) = self.pending.pop_front() {
            let quick = matches!(a, Action::Direct(..));
            if self.perform(a)
                && quick
                && self.scene_elapsed.is_none()
                && let Some(approach) = self.pending.pop_front()
            {
                self.perform(approach);
            }
        }
    }
    fn opening(&mut self, panel: Panel) {
        if panel == Panel::Timeline {
            self.flush();
        }
        self.panel = panel;
        self.cursor = 0;
        self.pending.clear();
        self.selected = None;
        self.animation = 0.;
        self.scene_elapsed = None;
        self.effect = None;
        self.playing = false;
        self.toast_time = 0.;
    }
    fn resume(&mut self) {
        self.opening(if !self.title && self.h.state().end.is_some() {
            Panel::End
        } else {
            Panel::None
        });
    }
    fn turn_page(&mut self, cmd: &str, count: usize) -> Option<usize> {
        if count == 0 {
            return None;
        }
        let i = self.cursor.min(count - 1);
        match cmd {
            "up" | "left" | "prev" => self.cursor = (i + count - 1) % count,
            "down" | "right" | "next" | "tab" => self.cursor = (i + 1) % count,
            "ok" | "wait" => return Some(i),
            _ => {
                let n = if let Some(n) = cmd.strip_prefix("pick:") {
                    n.parse::<usize>().ok()?
                } else {
                    cmd.parse::<usize>().ok()?.checked_sub(1)?
                };
                if n < count {
                    return Some(n);
                }
            }
        }
        None
    }
    fn prompt_input(&mut self, cmd: &str) {
        let Some(p) = &self.h.state().prompt else {
            return;
        };
        let n = p.choices.len();
        let pick = if cmd == "back" {
            if n == 0 {
                Some(0)
            } else {
                p.choices.iter().position(|label| {
                    matches!(
                        label.as_str(),
                        "返回游戏" | "离开" | "退出" | "退出设置" | "取消" | "下次再说"
                    )
                })
            }
        } else {
            self.turn_page(cmd, n.max(1))
        };
        if let Some(i) = pick {
            self.perform(Action::Choose(i as u16));
        }
    }
    fn item(&mut self, id: &str, quick: bool) {
        let s = self.h.state();
        if s.item(id) <= 0 {
            let name = self.d.items[id]["name"].as_str().unwrap_or("该道具");
            self.message(format!("你还没有{name}"));
            return;
        }
        let active = self.selected.as_deref() == Some(id);
        self.selected = None;
        match id {
            "book" => self.opening(Panel::Book),
            "fly" => self.open_floors(true),
            "I300" | "wand" | "snow" => {
                self.perform(Action::Use(id.into()));
            }
            _ if self.d.items[id]["cls"] != "tools" || id.ends_with("Key") && id != "bigKey" => {
                self.selected = Some(id.into())
            }
            _ if !active && !quick => {
                self.selected = Some(id.into());
                self.message("再次点击或按回车使用，右键取消");
            }
            _ => {
                self.perform(Action::Use(id.into()));
            }
        }
    }
    fn quick(&mut self, ids: &[&str]) {
        for &id in ids {
            if self.h.state().item(id) > 0 && self.perform(Action::Shortcut(id.into())) {
                return;
            }
        }
        self.message("当前没有可用的道具");
    }
    fn field(&mut self, cmd: &str) {
        if let Some(id) = cmd.strip_prefix("item:") {
            self.item(id, false);
            return;
        }
        if let Some(id) = self.selected.take() {
            if matches!(cmd, "back" | "ignore") {
                self.toast_time = 0.;
                return;
            }
            let s = self.h.state();
            let center = id == "centerFly" && cmd == format!("map:{}:{}", 12 - s.x, 12 - s.y);
            if center || matches!(cmd, "wait" | "ok") {
                self.item(&id, true);
                return;
            }
        }
        if let Some(a) = Action::step(cmd) {
            self.perform(a);
            return;
        }
        if let Some((x, y)) = cmd.strip_prefix("map:").and_then(|p| p.split_once(':')) {
            if let (Ok(x), Ok(y)) = (x.parse(), y.parse()) {
                let s = self.h.state();
                let quick = self.click_direct && self.animation <= 0.;
                let route = quick
                    .then(|| movement::shortcut(s, &self.d, x, y))
                    .flatten()
                    .or_else(|| play::click(s, &self.d, x, y));
                if let Some(route) = route {
                    self.pending = route.into();
                    self.follow();
                } else {
                    self.message("无法直接到达这里");
                }
            }
            return;
        }
        match cmd {
            "settings" | "back" => self.opening(Panel::Settings),
            "keyboard" => self.opening(Panel::Keyboard),
            "stats" => self.open_stats(),
            "cursor" => self.open_cursor(),
            "shop" => self.message("本塔没有快捷商店，请前往楼层内的商店或祭坛"),
            "help" => self.item("I300", true),
            "keys" => self.opening(Panel::KeyGuide),
            "book" => self.item("book", true),
            "fly" => self.item("fly", true),
            "log" => self.item("wand", true),
            "turn" => {
                self.perform(Action::Turn);
            }
            // This edition explicitly turns off enableGentleClick. Space and
            // 7 confirm menus, but never move the hero onto an adjacent item.
            "wait" | "ok" | "7" => (),
            "prev" | "next" | "browse" => self.open_floors(false),
            "1" => self.quick(&["pickaxe"]),
            "2" => self.quick(&["bomb", "hammer"]),
            "3" => self.item("centerFly", false),
            "4" => self.quick(&["icePickaxe", "earthquake", "upFly", "downFly"]),
            _ => (),
        }
    }
    fn input_game(&mut self, cmd: &str) {
        if self.playing {
            self.playing = false;
            self.opening(Panel::Timeline);
            return;
        }
        if self.scene_elapsed.is_some() {
            if matches!(cmd, "skip" | "back" | "ok" | "wait") {
                self.scene_elapsed = None;
                self.cue.clear();
            } else if cmd == "undo" {
                self.rewind(false);
            }
            return;
        }
        if cmd == "ignore" {
            return;
        }
        if !self.pending.is_empty() {
            let (x, y) = self.route_end();
            self.pending.clear();
            if cmd == "back" {
                return;
            }
            if cmd == format!("map:{x}:{y}")
                && let Some(route) = movement::shortcut(self.h.state(), &self.d, x, y)
            {
                self.pending = route.into();
                self.follow();
                return;
            }
        }
        if self.panel != Panel::None {
            self.panel_input(cmd);
            return;
        }
        if self.title {
            let cmd = match self.turn_page(cmd, 3) {
                Some(i) => ["start", "load", "replay"][i],
                None => cmd,
            };
            match cmd {
                "start" => self.start(),
                "load" => self.open_slots(false),
                "replay" | "time" => self.open_replays(),
                "back" => self.opening(Panel::Quit),
                _ => (),
            }
            return;
        }
        match cmd {
            "save" => self.open_slots(true),
            "load" => self.open_slots(false),
            "time" | "replay" => self.opening(Panel::Timeline),
            "restart" => self.opening(Panel::Restart),
            "undo" | "autoload" => self.rewind(false),
            "redo" => self.rewind(true),
            _ if self.h.state().prompt.is_some() => self.prompt_input(cmd),
            "5" => self.rewind(false),
            "6" => self.rewind(true),
            _ => self.field(cmd),
        }
    }
    fn rewind(&mut self, forward: bool) {
        let at = self.h.step();
        if forward {
            self.h.seek(at + 1);
        } else {
            self.h.undo();
        }
        self.rest(false);
        if at == self.h.step() {
            self.message(if forward {
                "已经是最新一步"
            } else {
                "已经是游戏开头"
            });
        } else {
            self.dirty = !self.watching;
            self.message(format!(
                "第 {} / {} 步　路线 {} / {}",
                self.h.step(),
                self.h.total(),
                self.h.branch() + 1,
                self.h.branches()
            ));
        }
    }
    fn advance_replay(&mut self) {
        if self.h.step() >= self.h.total() {
            self.rest(false);
            self.message("录像结束，可以接着玩");
            return;
        }
        self.h.seek(self.h.step() + 1);
        self.animation = 0.;
        if let Some((before, action)) = self.h.previous() {
            let next = self.h.state();
            self.motion = (before.x - next.x, before.y - next.y);
            if before.f == next.f
                && action.direction().is_some()
                && self.motion.0.abs() + self.motion.1.abs() == 1
            {
                self.animation = STEP_TIME;
            }
        }
        self.feedback();
        self.delay += if self.h.state().prompt.is_some() {
            1.6
        } else {
            0.12
        } / RATES[self.rate];
    }
}

impl Desktop for Game {
    fn zoom(&self) -> u32 {
        self.zoom
    }
    fn pixel_perfect(&self) -> bool {
        true
    }
    fn fps(&self) -> u32 {
        30
    }
    fn key(&self, code: KeyCode) -> Option<&'static str> {
        use KeyCode::*;
        Some(match code {
            KeyS => "save",
            KeyD => "load",
            KeyA => "undo",
            KeyW => "redo",
            KeyX => "book",
            KeyG => "fly",
            KeyH => "keys",
            KeyM => "log",
            KeyN => "restart",
            KeyZ => "turn",
            KeyR => "replay",
            KeyT => "time",
            KeyB => "stats",
            KeyV => "shop",
            KeyC => "ok",
            KeyK => "keyboard",
            KeyE if self.panel == Panel::Timeline => "export",
            KeyE => "cursor",
            Home => "home",
            End => "end",
            _ => return None,
        })
    }
    fn draw(&self, a: &mut Art, tick: usize) {
        a.reset(tick);
        if let Some(t) = self.scene_elapsed {
            let s = self.h.state();
            s.script.scene.draw(a, &self.v, s, &self.d, tick, t);
            a.hits.clear();
            a.action([0, 0, 640, 422], "skip");
            self.v.status_text(
                a,
                if self.playing {
                    "录像回放　点击或按键暂停"
                } else {
                    "点击或按空格跳过这段动画"
                },
            );
            return;
        }
        if self.title {
            self.v.title(a, self.cursor);
        } else {
            let s = self.h.state();
            let t = (32. * self.animation / STEP_TIME).round() as i32;
            let offset = (t * self.motion.0, t * self.motion.1);
            self.v.game(a, s, &self.d, tick, offset);
            self.draw_route(a);
            if let Some(effect) = &self.effect {
                effect.draw(a, &self.v, &self.d);
            }
            if s.has("__curtain__") {
                a.rect([MAP_X, MAP_Y, 352, 352], 0);
            }
            if let Some(id) = &self.selected {
                self.v.item_info(a, &self.d, id);
                if id == "centerFly" {
                    a.border(
                        [MAP_X + (11 - s.x) * 32, MAP_Y + (11 - s.y) * 32, 32, 32],
                        dialog::YELLOW,
                    );
                }
            }
            if let Some(p) = &s.prompt {
                let choice = match (self.playing, self.h.next_action()) {
                    (true, Some(Action::Choose(i))) => usize::from(*i),
                    _ => self.cursor,
                };
                dialog::prompt(a, &self.v, &self.d, p, choice, tick);
            }
        }
        self.draw_panel(a, tick);
        if self.panel == Panel::KeyGuide {
            return;
        }
        if self.playing {
            self.v.status_text(
                a,
                &format!(
                    "录像回放  {} / {}    ×{}     点击或按键暂停",
                    self.h.step(),
                    self.h.total(),
                    RATES[self.rate]
                ),
            );
            a.action([0, 0, 640, 422], "pause");
        } else if self.toast_time > 0. {
            self.v.status_text(a, &self.toast);
        } else if !self.title && !self.h.state().tip.is_empty() {
            self.v.status_text(a, "");
        }
    }
    fn update(&mut self, dt: f32) {
        if let Some(t) = &mut self.smoke {
            *t -= dt;
            if *t <= 0. {
                self.quit = true;
            }
        }
        if self.animate(dt) {
            // No further input or replay step while a cutscene is in flight.
        } else if self.playing {
            self.delay -= dt;
            // At 10x several inputs can fall in one display frame. Keep the
            // fractional remainder but never skip over a scripted scene.
            for _ in 0..12 {
                if self.delay > 0. || !self.playing || self.scene_elapsed.is_some() {
                    break;
                }
                self.advance_replay();
            }
        } else if self.animation <= 0. && !self.pending.is_empty() {
            self.follow();
        }
        self.save_delay -= dt;
        if self.dirty && self.save_delay <= 0. {
            self.flush();
        }
    }
    fn input(&mut self, cmd: &str) {
        self.input_game(cmd);
    }
    fn music(&self) -> &str {
        if !self.title && self.audio {
            &self.h.state().music
        } else {
            ""
        }
    }
    fn cue(&mut self) -> String {
        let cue = std::mem::take(&mut self.cue);
        if self.audio { cue } else { String::new() }
    }
    fn quitting(&self) -> bool {
        self.quit
    }
    fn dropped(&mut self, path: &Path) {
        self.import(path, false);
    }
    fn scrub(&mut self, (x, y): (i32, i32)) -> bool {
        if self.panel == Panel::Timeline && (169..=470).contains(&x) && (162..=188).contains(&y) {
            self.h
                .seek(((x - 169) as usize * self.h.total() + 150) / 301);
            return true;
        }
        false
    }
}

impl Drop for Game {
    fn drop(&mut self) {
        self.flush();
    }
}
