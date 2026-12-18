use crate::{archive, lens, model::*, project::*, ui};
use bevy::prelude::Resource;
use mota::{canvas::Desktop, paint::Art};
use mota_sim::*;
use std::{
    collections::VecDeque,
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};
mod orders;
mod show;
mod time;

#[derive(Resource, Clone)]
pub struct Player {
    pub book: Arc<Book>,
    pub scene: usize,
    pub tape: History,
    pub page: Page,
    pub selected: At,
    pub notice: String,
    pub quit: bool,
    pub dir: PathBuf,
    mark: Option<(usize, usize)>,
    pub external: bool,
    aligned: Option<[usize; 2]>,
    previous: Page,
    menu: usize,
    part: usize,
    log: Vec<String>,
    queue: VecDeque<At>,
    sfx: String,
    ttl: f32,
    delay: f32,
    playing: bool,
    speed: usize,
    pub sandbox: bool,
}
impl Player {
    pub fn new(book: Arc<Book>, slot: &str) -> Self {
        let m = &book.scenes[0];
        let dir = book.home.join("saves").join(slot);
        Self {
            selected: m.w().player_at(&m.w().start),
            tape: m.initial(),
            dir,
            book,
            scene: 0,
            page: Page::Title,
            notice: String::new(),
            quit: false,
            mark: None,
            external: false,
            aligned: None,
            previous: Page::Title,
            menu: 0,
            part: 0,
            log: vec![],
            queue: VecDeque::new(),
            sfx: String::new(),
            ttl: 0.,
            delay: 0.,
            playing: false,
            speed: 1,
            sandbox: false,
        }
    }
    pub fn m(&self) -> &Mission {
        &self.book.scenes[self.scene]
    }
    pub fn s(&self) -> &State {
        self.tape.state()
    }
    pub fn at(&self) -> At {
        self.m().w().player_at(self.s())
    }
    pub fn warn(&mut self, text: String) {
        self.notice = text;
        self.ttl = 3.;
        self.sfx = "error".into()
    }
    fn focus(&mut self) {
        self.selected = self.at();
        self.menu = 0;
        self.queue.clear();
        self.delay = 0.;
        self.playing = false;
    }
    fn live(&mut self) {
        self.mark = None;
        self.external = false;
        self.aligned = None;
        self.focus();
        self.page = if self.m().won(self.s()) {
            Page::End
        } else {
            Page::Play
        };
    }
    pub fn send(&mut self, cmd: &str, fast: bool) -> Result<(), String> {
        use Page::*;
        self.notice.clear();
        self.queue.clear();
        if cmd == "quit" && !self.sandbox {
            self.quit = true;
            return Ok(());
        }
        if cmd == "help" && matches!(self.page, Play | Pause | Title) {
            self.previous = self.page;
            self.page = Help;
            return Ok(());
        }
        if cmd == "time" && matches!(self.page, Play | End) {
            self.mark = Some((self.tape.branch(), self.tape.step()));
            self.focus();
            self.page = Time;
            self.sfx = "time".into();
            return Ok(());
        }
        match self.page {
            Title => match cmd {
                "new" | "ok" => {
                    self.backup()?;
                    self.tape = self.m().initial();
                    self.live();
                    self.sfx = "ok".into();
                    self.save()?
                }
                "resume" => {
                    let text = read_record(&self.auto())?;
                    self.tape = self.m().decode(&text)?;
                    self.live()
                }
                "up" | "left" => self.scene = (self.scene + 2) % 3,
                "down" | "right" | "tab" => self.scene = (self.scene + 1) % 3,
                _ => {
                    self.scene = cmd
                        .strip_prefix("scene:")
                        .and_then(|n| n.parse().ok())
                        .filter(|n: &usize| *n < 3)
                        .ok_or("请选择场景")?
                }
            },
            Pause | End => match cmd {
                "resume" | "back" | "ok" if self.page == Pause => self.live(),
                "title" | "back" | "ok" => {
                    self.save()?;
                    self.page = Title
                }
                _ => return Err("请先返回游戏".into()),
            },
            Play | Time if cmd == "log" || cmd == "book" => {
                self.playing = false;
                self.previous = self.page;
                self.part = 0;
                self.page = if cmd == "book" { Book } else { Log };
                self.log = self.reader()
            }
            Play => match cmd {
                "back" | "pause" => self.page = Pause,
                "undo" => {
                    if !self.tape.undo() {
                        return Err("已在起点".into());
                    }
                    self.live();
                    self.sfx = "time".into();
                    self.save()?
                }
                _ => {
                    let before = self.tape.step();
                    let mut result = self.order(cmd);
                    while fast && result.is_ok() && !self.queue.is_empty() {
                        result = self.walk();
                    }
                    if result.is_err() {
                        self.queue.clear();
                    }
                    // A moving obstacle can block the rest of a valid multi-step walk.
                    if self.tape.step() != before {
                        self.save()?
                    }
                    result?;
                }
            },
            Time => self.time(cmd)?,
            Help => self.page = self.previous,
            Book | Log => match cmd {
                "prev" | "up" | "left" => self.part = self.part.saturating_sub(1),
                "next" | "down" | "right" => {
                    self.part = (self.part + 1).min(self.log.len().saturating_sub(1) / 10)
                }
                _ => self.page = self.previous,
            },
        }
        Ok(())
    }
}
impl Desktop for Player {
    fn draw(&self, a: &mut Art, tick: usize) {
        ui::draw(a, &self.screen(), tick)
    }
    fn input(&mut self, cmd: &str) {
        if let Err(e) = self.send(cmd, false) {
            self.warn(e)
        }
    }
    fn update(&mut self, dt: f32) {
        self.ttl -= dt;
        if self.ttl <= 0. {
            self.notice.clear()
        }
        self.delay -= dt;
        if self.delay > 0. {
            return;
        }
        if !self.queue.is_empty() {
            if let Err(e) = self.walk().and_then(|_| self.save()) {
                self.queue.clear();
                self.warn(e)
            }
        } else if self.page == Page::Time && self.playing {
            self.tape.seek(self.tape.step() + 1);
            self.selected = self.at();
            self.delay = 0.52 / self.speed as f32;
            self.playing = self.tape.step() < self.tape.total();
            self.sfx = self.recent().map(|(_, _, fx)| fx).unwrap_or_default();
        }
    }
    fn music(&self) -> &str {
        if matches!(self.page, Page::Title | Page::Help) {
            return "post";
        }
        if self.page == Page::End {
            return "roof";
        }
        match self.m().data.maps[self.m().w().floor(self.at())].ground {
            4 => "sneak",
            2 => "roof",
            _ => "post",
        }
    }
    fn cue(&mut self) -> String {
        std::mem::take(&mut self.sfx)
    }
    fn quitting(&self) -> bool {
        self.quit
    }
    fn dropped(&mut self, path: &Path) {
        if let Err(e) = self.import(path) {
            self.warn(e)
        }
    }
    fn scrub(&mut self, point: (i32, i32)) -> bool {
        if self.page != Page::Time || !mota::paint::inside(ui::SCRUB, point) {
            return false;
        }
        let [x, _, w, _] = ui::SCRUB;
        let step = (((point.0 - x) as f64 * self.tape.total() as f64) / (w - 1) as f64).round();
        self.tape.seek(step as usize);
        self.focus();
        true
    }
}
fn read_record(path: &Path) -> Result<String, String> {
    if !path
        .extension()
        .is_some_and(|x| x.eq_ignore_ascii_case("mtr"))
        || !path.is_file()
        || fs::metadata(path).map_err(|e| e.to_string())?.len() > 1024 * 1024
    {
        return Err("请使用本工程的 .mtr 文件".into());
    }
    fs::read_to_string(path).map_err(|e| e.to_string())
}
