use crate::history::{Frame, History};
use crate::{
    data::{Floor, Tower, index, xy},
    events::Event,
    run::{Run, square},
    save::Saves,
};
use bevy::prelude::Resource;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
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
    Towers,
    Replays,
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
    pub time: History,
    pub(crate) batch: bool,
    pub(crate) dirty: bool,
    pub agent: bool,
    pub studio: bool,
    pub details: bool,
    pub browser: crate::viewer::Browser,
    pub extra_cue: String,
    pub(crate) talk_at: usize,
}
impl Game {
    pub(crate) fn slot(tower: &Tower, agent: bool) -> Saves {
        let mut slot = std::path::PathBuf::from("saves");
        if tower.project.path.canonicalize().ok()
            != std::path::Path::new("assets/Duskbell.mota")
                .canonicalize()
                .ok()
        {
            use std::hash::{Hash, Hasher};
            let mut id = std::collections::hash_map::DefaultHasher::new();
            tower
                .project
                .path
                .canonicalize()
                .unwrap_or_else(|_| tower.project.path.clone())
                .hash(&mut id);
            slot.push(format!("project-{:016x}", id.finish()));
        }
        if tower.campaign != "tower" {
            slot.push(format!("tower-{}", tower.campaign));
        }
        if agent {
            slot.push("lumi");
        }
        Saves(slot)
    }
    pub fn new(tower: Tower, agent: bool, author: bool) -> Self {
        let saves = Self::slot(&tower, agent);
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
            time: History::default(),
            agent,
            batch: false,
            dirty: false,
            studio: false,
            details: true,
            browser: Default::default(),
            extra_cue: String::new(),
            talk_at: 0,
        }
    }
    pub fn room(&self) -> &Floor {
        &self.tower.floors[self.run.floor]
    }
    pub fn music(&self) -> &str {
        match self.page {
            End => "tea",
            View => &self.browser.preview,
            Title | Confirm | Towers | Replays => "dusk",
            _ if !self.room().bgm.is_empty() => &self.room().bgm,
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
    fn start(&mut self, r: Run, slot: Option<bool>) {
        self.run = r;
        self.time = History::default();
        self.open(if self.run.won { End } else { Play });
        self.restore_line(slot);
        self.cue = "bell";
    }
    fn select(&mut self, n: usize) -> Result<bool, String> {
        let opts = self.options();
        let choice = opts.get(n).ok_or("此处没有该选项")?;
        self.cursor = n;
        match self.page {
            Towers => {
                let id = self
                    .tower
                    .project
                    .towers
                    .keys()
                    .nth(n)
                    .cloned()
                    .ok_or("塔不存在")?;
                self.open_project(&id)?;
                self.open(Title);
            }
            Replays => {
                let file = self.time.library.get(n).cloned().ok_or("回放库为空")?;
                self.movie(Some(&file))?;
            }
            Book => {
                self.back();
            }
            Shop => {
                self.tower.hooks.buy.ok_or("商店未启用")?(
                    &mut self.run,
                    &self.tower.book.shop[n],
                )?;
                self.cue = "shop";
                self.notice = self.run.events[0].clone();
                return Ok(true);
            }
            Talk => {
                self.tower.hooks.answer.ok_or("剧情未启用")?(
                    &mut self.run,
                    &self.tower,
                    self.talk_at,
                    n,
                )?;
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
            End if n == 0 => {
                self.run.won = false;
                self.run.events.pop_front();
                self.open(Play);
                return Ok(true);
            }
            _ => match choice.as_str() {
                "开始旅程" if self.saves.exists(false) => self.open(Confirm),
                "开始旅程" | "重新启程" => {
                    self.start(Run::new(&self.tower), None);
                    self.autosave();
                }
                "继续旅程" => self.start(self.saves.read(&self.tower, false)?, Some(false)),
                "保留原进度" | "返回标题" => self.open(Title),
                "回到塔中" => self.open(Play),
                "读取存档" => self.load()?,
                "手动存档" => self.save()?,
                "切换塔楼" => self.open(Towers),
                "回放收藏" => self.library(),
                "时间机器" => {
                    self.open(Play);
                    self.movie(None)?;
                }
                "导出回放" => {
                    self.export_movie()?;
                    self.open(Play);
                }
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
            Confirm | End | Replays | Towers => Title,
            Play => Pause,
            _ => Play,
        };
        self.open(p);
    }
    /// Run a bounded command prefix. Authorization is supplied by the caller and
    /// reevaluated after each transition. Only successful actions enter history.
    pub fn act_batch<'a>(
        &mut self,
        actions: &'a str,
        allowed: impl Fn(&Self, &str) -> bool,
    ) -> Result<(usize, Option<&'a str>), &'static str> {
        if actions.trim().is_empty() || actions.split_whitespace().take(513).count() > 512 {
            return Err("需要 1–512 个 actions");
        }
        let mut done = 0;
        let mut stop = None;
        self.batch = true;
        for cmd in actions.split_whitespace() {
            if !allowed(self, cmd) {
                self.notice = "当前模式不支持此操作".into();
                stop = Some(cmd);
                break;
            }
            if !self.act(cmd) {
                stop = Some(cmd);
                break;
            }
            done += 1;
            if self.quit {
                break;
            }
        }
        self.batch = false;
        self.flush();
        Ok((done, stop))
    }
    pub(crate) fn autosave(&mut self) {
        self.dirty = true;
        if !self.batch {
            self.flush();
        }
    }
    pub fn flush(&mut self) {
        if !self.dirty {
            return;
        }
        self.dirty = false;
        if let Err(e) = self
            .saves
            .write(&self.run, false)
            .and_then(|_| self.archive(false))
        {
            self.notice = e;
        }
    }
    fn save(&mut self) -> Result<(), String> {
        self.saves.write(&self.run, true)?;
        self.archive(true)?;
        self.notice = "已写入手动存档".into();
        self.cue = "bell";
        Ok(())
    }
    fn load(&mut self) -> Result<(), String> {
        self.start(self.saves.read(&self.tower, true)?, Some(true));
        self.autosave();
        self.notice = "已读取手动存档".into();
        Ok(())
    }

    pub fn act(&mut self, action: &str) -> bool {
        self.notice.clear();
        self.cue = "";
        self.extra_cue.clear();
        self.run.sound.clear();
        self.revision += 1;
        let before = self.run.clone();
        let origin = self.page;
        let player = self.time.player.is_some();
        if self.batch && matches!(origin, Title | Replays | Towers | Confirm) {
            self.flush();
        }
        match self.dispatch(action) {
            Ok(changed) => {
                if !self.run.sound.is_empty() {
                    self.extra_cue = std::mem::take(&mut self.run.sound);
                }
                let dialogue = matches!(
                    (origin, self.page),
                    (Play, Talk | Shop) | (Talk | Shop, Play)
                );
                if !player
                    && self.time.player.is_none()
                    && (changed
                        || dialogue && action == "back"
                        || matches!((origin, self.page), (Play, Talk | Shop))
                            && !matches!(action, "undo" | "redo" | "load"))
                {
                    if self.tower.hooks.history && !self.time.tape.nodes.is_empty() {
                        let frame = Frame::capture(self);
                        let cue = if self.extra_cue.is_empty() {
                            self.cue
                        } else {
                            &self.extra_cue
                        };
                        self.time.tape.push(&before, frame, action, cue);
                    }
                    self.autosave();
                }
            }
            Err(e) => {
                self.run = before;
                self.cue = "deny";
                self.notice = e;
                return false;
            }
        }
        true
    }
    fn dispatch(&mut self, a: &str) -> Result<bool, String> {
        if a.len() > 128 {
            return Err("操作名过长".into());
        }
        if self.time.player.is_some() && a != "mute" {
            self.player_action(a)?;
            return Ok(false);
        }
        if self.page == View && a != "mute" {
            self.viewer_action(a)?;
            return Ok(false);
        }
        if matches!(a, "time" | "undo" | "redo" | "record")
            && matches!(self.page, Play | Pause | Shop | Talk | End)
        {
            if !self.tower.hooks.history || self.time.tape.nodes.is_empty() {
                return Err("当前工程未启用时间机器".into());
            }
            match a {
                "time" => self.movie(None)?,
                "record" => self.export_movie()?,
                _ => self.walk_history(a == "redo")?,
            }
            return Ok(false);
        }
        if self.page == Title && a == "time" && self.tower.hooks.history {
            self.library();
            return Ok(false);
        }
        if self.page == Title && a == "towers" {
            self.open(Towers);
            return Ok(false);
        }
        if self.page == Title && a.starts_with("campaign:") {
            self.open_project(&a[9..])?;
            return Ok(false);
        }
        if self.page == Book {
            if a == "ok" {
                self.back();
                return Ok(false);
            }
            if let Some(index) = a.strip_prefix('册').or_else(|| {
                a.as_bytes()
                    .first()
                    .is_some_and(u8::is_ascii_digit)
                    .then_some(a)
            }) {
                let n = index
                    .parse::<usize>()
                    .ok()
                    .and_then(|k| k.checked_sub(1))
                    .filter(|&k| k < self.options().len())
                    .ok_or("没有这个敌人")?;
                self.cursor = n;
                return Ok(false);
            }
        }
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
        if a == "view" && self.author && matches!(self.page, Title | Play | Pause) {
            self.open(View);
            return Ok(false);
        }
        if self.page != Play {
            if (a == "fly" && self.page == Fly) || (a == "book" && self.page == Book) {
                self.back();
                return Ok(false);
            }
            let size = self.options().len().max(1);
            match a {
                "prev" => self.cursor = self.cursor.saturating_sub(7),
                "next" => self.cursor = (self.cursor + 7).min(size - 1),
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
                if self.tower.hooks.pickup.is_none() {
                    return Err("道具插件未启用".into());
                }
                if self.run.hero.bread == 0 {
                    return Err("背包里没有黄油面包".into());
                }
                self.run.hero.bread -= 1;
                self.run.hero.hp = self.run.hero.hp.saturating_add(160);
                self.run.log("黄油面包 · 生命 +160");
                self.cue = "pick";
                return Ok(true);
            }
            "details" => {
                self.details = !self.details;
                return Ok(false);
            }
            "book" => {
                if self.tower.hooks.analyze.is_none() {
                    return Err("战斗插件未启用".into());
                }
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
