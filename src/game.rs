use crate::{
    data::{Floor, Tower, index, xy},
    events::Event,
    run::{Run, square},
    save::Saves,
};
use bevy::prelude::Resource;
use std::collections::VecDeque;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Title,
    Confirm,
    Play,
    Pause,
    Shop,
    Talk,
    Book,
    Fly,
    Guide,
    End,
    View,
}
use Page::*;

#[derive(Resource)]
pub struct Game {
    pub tower: Tower,
    pub run: Run,
    pub page: Page,
    pub cursor: usize,
    pub view_floor: usize,
    pub draft: crate::draft::Draft,
    pub focus: usize,
    pub return_to: Page,
    pub notice: String,
    pub cue: &'static str,
    pub muted: bool,
    pub audio_enabled: bool,
    pub quit: bool,
    pub revision: u64,
    pub show_loss: bool,
    pub saves: Saves,
    pub author: bool,
    history: VecDeque<Run>,
    pub(crate) talk_at: usize,
}
impl Game {
    pub fn new(tower: Tower, agent: bool, author: bool) -> Self {
        let mut slot = std::path::PathBuf::from("saves");
        if tower.campaign != "tower" {
            slot.push(format!("tower-{}", tower.campaign));
        }
        if agent {
            slot.push("lumi");
        }
        let saves = Saves(slot);
        let run = Run::new(&tower);
        Self {
            tower,
            run,
            page: Title,
            cursor: 0,
            view_floor: 0,
            draft: Default::default(),
            focus: 0,
            return_to: Title,
            notice: String::new(),
            cue: "",
            muted: false,
            audio_enabled: true,
            quit: false,
            revision: 0,
            show_loss: true,
            saves,
            author,
            history: VecDeque::new(),
            talk_at: 0,
        }
    }
    pub fn room(&self) -> &Floor {
        &self.tower.floors[self.run.floor]
    }
    pub fn music(&self) -> &str {
        match self.page {
            End => "tea",
            Title | Confirm => "dusk",
            _ => &self.tower.book.themes[self.room().zone],
        }
    }
    pub fn end_text(&self) -> (&str, &str) {
        let [name, story] = if self.run.hero.bell >= self.tower.bells() {
            &self.tower.book.complete
        } else {
            &self.tower.book.ending
        };
        (name, story)
    }
    pub fn open(&mut self, p: Page) {
        if matches!(p, Guide | View) {
            self.return_to = self.page;
        }
        self.page = p;
        self.cursor = if p == Fly { self.run.floor } else { 0 };
        if p == View {
            self.view_floor = self.run.floor;
            self.focus = self.run.pos;
        }
    }
    fn start(&mut self, r: Run) {
        self.run = r;
        self.history.clear();
        self.open(if self.run.won { End } else { Play });
        self.cue = "bell";
    }
    fn select(&mut self, n: usize) -> Result<bool, String> {
        let opts = self.options();
        let choice = opts.get(n).ok_or("此处没有该选项")?;
        self.cursor = n;
        match self.page {
            Shop => {
                self.run.buy(&self.tower.book.shop[n])?;
                self.cue = "shop";
                self.notice = self.run.events[0].clone();
                return Ok(true);
            }
            Talk => {
                self.run.answer(&self.tower, self.talk_at, n)?;
                if self.run.won {
                    self.cue = "win";
                    self.open(End)
                } else {
                    self.open(Play);
                    self.cue = "pick"
                }
                return Ok(true);
            }
            Fly => {
                self.run.jump(&self.tower, n, false);
                self.open(Play);
                self.cue = "stairs";
                return Ok(true);
            }
            _ => match choice.as_str() {
                "开始旅程" if self.saves.exists(false) => self.open(Confirm),
                "开始旅程" | "重新启程" => {
                    self.start(Run::new(&self.tower));
                    self.autosave();
                }
                "继续旅程" => self.start(self.saves.read(&self.tower, false)?),
                "回到敲钟前" => {
                    self.run.won = false;
                    self.run.events.pop_front();
                    self.open(Play);
                    self.autosave();
                }
                "保留原进度" | "返回标题" => self.open(Title),
                "回到塔中" => self.open(Play),
                "读取存档" => self.load()?,
                "手动存档" => self.save()?,
                "退出游戏" => self.quit = true,
                "操作指南" => self.open(Guide),
                "塔楼查看器" => self.open(View),
                _ => self.back(),
            },
        }
        Ok(false)
    }
    fn back(&mut self) {
        let p = match self.page {
            Guide | View => self.return_to,
            Title => Title,
            Confirm | End => Title,
            Play => Pause,
            _ => Play,
        };
        self.open(p);
    }
    fn autosave(&mut self) {
        if let Err(e) = self.saves.write(&self.run, false) {
            self.notice = e;
        }
    }
    fn save(&mut self) -> Result<(), String> {
        self.saves.write(&self.run, true)?;
        self.notice = "已写入手动存档".into();
        self.cue = "bell";
        Ok(())
    }
    fn load(&mut self) -> Result<(), String> {
        self.start(self.saves.read(&self.tower, true)?);
        self.autosave();
        self.notice = "已读取手动存档".into();
        Ok(())
    }

    pub fn act(&mut self, action: &str) -> bool {
        self.notice.clear();
        self.cue = "";
        self.revision += 1;
        let before = self.run.clone();
        match self.dispatch(action) {
            Ok(true) => {
                self.history.push_front(before);
                self.history.truncate(192);
                self.autosave();
            }
            Err(e) => {
                self.run = before;
                self.cue = "deny";
                self.notice = e;
                return false;
            }
            _ => {}
        }
        true
    }
    fn dispatch(&mut self, a: &str) -> Result<bool, String> {
        if a == "back" {
            self.back();
            return Ok(false);
        }
        if a == "mute" {
            if self.audio_enabled {
                self.muted = !self.muted;
                self.notice = if self.muted {
                    "已静音"
                } else {
                    "已恢复声音"
                }
                .into();
            } else {
                self.notice = "本次静音启动，正常启动后可打开声音".into();
            }
            return Ok(false);
        }
        if a == "view" && self.author && matches!(self.page, Title | Play | Pause | View) {
            if self.page == View {
                self.back()
            } else {
                self.open(View)
            }
            return Ok(false);
        }
        if self.page == View {
            let n = self.tower.floors.len();
            match a {
                "left" | "prev" => self.view_floor = (self.view_floor + n - 1) % n,
                "right" | "next" => self.view_floor = (self.view_floor + 1) % n,
                "copy" | "paste" | "clear" | "export" | "undo" => {
                    self.notice = self
                        .draft
                        .edit(&self.tower, self.view_floor, self.focus, a)?;
                }
                "reload" => {
                    if self.return_to != Title {
                        return Err("请从标题页打开查看器，再重读数据".into());
                    }
                    self.tower = Tower::load(&self.tower.campaign)?;
                    self.draft = Default::default();
                    self.view_floor = self.view_floor.min(self.tower.floors.len() - 1);
                    self.run = Run::new(&self.tower);
                    self.history.clear();
                    self.notice = "已从磁盘重新读取".into();
                }
                _ => self.focus = square(a).ok_or("点选任意格子查看原始数据")?,
            }
            return Ok(false);
        }
        if self.page != Play {
            if (a == "fly" && self.page == Fly) || (a == "book" && self.page == Book) {
                self.back();
                return Ok(false);
            }
            let size = self.options().len().max(1);
            match a {
                "up" | "left" => self.cursor = (self.cursor + size - 1) % size,
                "down" | "right" => self.cursor = (self.cursor + 1) % size,
                "ok" => return self.select(self.cursor),
                _ => {
                    return self.select(
                        a.parse::<usize>()
                            .ok()
                            .and_then(|k| k.checked_sub(1))
                            .ok_or("请选择菜单中的序号")?,
                    );
                }
            }
            return Ok(false);
        }
        let (x, y) = xy(self.run.pos);
        let target = match a {
            "up" => index(x, y.wrapping_sub(1)),
            "down" => index(x, y + 1),
            "left" => index(x.wrapping_sub(1), y),
            "right" => index(x + 1, y),
            "ok" => Some(self.run.pos),
            "eat" => {
                if self.run.hero.bread == 0 {
                    return Err("背包里没有黄油面包".into());
                }
                self.run.hero.bread -= 1;
                self.run.hero.hp += 160;
                self.run.log("黄油面包 · 生命 +160");
                self.cue = "pick";
                return Ok(true);
            }
            "undo" => {
                self.run = self.history.pop_front().ok_or("已到本次旅程的起点")?;
                self.cue = "undo";
                self.notice = "已撤回上一步".into();
                self.autosave();
                return Ok(false);
            }
            "book" => {
                self.open(Book);
                return Ok(false);
            }
            "fly" => {
                self.open(Fly);
                return Ok(false);
            }
            "guide" => {
                self.open(Guide);
                return Ok(false);
            }
            "loss" => {
                self.show_loss = !self.show_loss;
                return Ok(false);
            }
            "save" => {
                self.save()?;
                return Ok(false);
            }
            "load" => {
                self.load()?;
                return Ok(false);
            }
            _ => square(a),
        }
        .ok_or("这里没有路")?;
        let pos = self.run.pos;
        match self.run.travel(&self.tower, target)? {
            Event::Shop => {
                self.open(Shop);
                self.cue = "talk";
            }
            Event::Talk(i) => {
                self.talk_at = i;
                self.open(Talk);
                self.cue = "talk";
            }
            Event::Sound(s) => {
                self.cue = s;
                return Ok(true);
            }
        }
        Ok(pos != self.run.pos)
    }
}
