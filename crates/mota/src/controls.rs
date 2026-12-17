//! UI state belongs to the player entity. Only domain actions enter the tape.
use crate::{rules::*, tape::Tape, world::*};
use bevy::prelude::{Component, Resource};
use std::path::PathBuf;
#[derive(Resource)]
pub struct Files {
    pub auto: PathBuf,
    pub manual: PathBuf,
    pub export: PathBuf,
    pub imported: Option<PathBuf>,
    pub data_only: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Title,
    Confirm,
    Play,
    Pause,
    Help,
    Bag,
    Shop,
    Book,
    Talk,
    End,
    Fly,
    Time,
}
use Page::*;
#[derive(Component, Default)]
pub struct View {
    pub page: Page,
    pub options: Vec<String>,
    pub cursor: usize,
    pub notice: String,
    pub muted: bool,
    pub loss: bool,
    pub critical: bool,
    pub line: usize,
    pub node: usize,
    pub turn: usize,
    pub total: usize,
    pub branches: usize,
    pub branch: usize,
    pub speed: f32,
    pub playing: bool,
    pub delta_atk: i32,
    pub delta_def: i32,
    pub time_label: String,
    pub can_undo: bool,
    pub can_redo: bool,
    pub dirty: bool,
    pub quit: bool,
    pub revision: u64,
    pub cue: String,
    pub external: bool,
    pub(crate) clock: f32,
    pub(crate) pose: Option<crate::feedback::Pose>,
    prior: Page,
    pub(crate) route: Vec<usize>,
    pub(crate) return_to: Page,
    pub(crate) confirm: bool,
}
fn options(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}
impl View {
    pub fn open(&mut self, page: Page) {
        self.page = page;
        self.cursor = 0;
        self.line = 0;
        self.delta_atk = 0;
        self.delta_def = 0;
    }
    pub fn sync<S: State>(&mut self, p: &Project, t: &Tape<S>) {
        self.node = if self.page == Time {
            self.route[self.turn]
        } else {
            t.cursor
        };
        let n = &t.nodes[self.node];
        let r = &n.state.run;
        self.can_undo = self.node > 0;
        self.can_redo = !n.children.is_empty();
        self.time_label = n.label.clone();
        self.options = match self.page {
            Title => options(&["开始新旅程", "继续游戏", "最近录像", "操作说明", "退出"]),
            Confirm => options(&["返回", "确认重新开始"]),
            Pause => options(&[
                "继续探索",
                "保存进度   F5",
                "读取存档   F9",
                "时间机器   T",
                "导出录像   P",
                "操作说明   H",
                "返回标题",
                "退出游戏",
            ]),
            Bag => r.hero.bag(),
            Shop => r.hero.shop(),
            Book => r
                .monsters()
                .iter()
                .map(|&i| p.label(i).to_owned())
                .collect(),
            Talk => {
                let scene = &p.scenes[r.scene.as_ref().unwrap()];
                if self.line + 1 < scene.lines.len() || scene.choices.is_empty() {
                    options(&["继续"])
                } else {
                    scene.choices.clone()
                }
            }
            End => options(&["时间机器", "导出录像", "返回标题"]),
            Fly => p
                .maps
                .iter()
                .enumerate()
                .filter(|(i, _)| r.rooms[*i].visited && *i != r.floor)
                .map(|(i, m)| format!("{:02}  {}", i + 1, m.name))
                .collect(),
            _ => vec![],
        };
        self.cursor = self.cursor.min(self.options.len().saturating_sub(1));
    }
    pub(crate) fn context(&mut self, r: &Run) {
        self.open(if r.end.is_some() {
            End
        } else if r.scene.is_some() {
            Talk
        } else if r.shop {
            Shop
        } else {
            Play
        })
    }
    // A batch can switch tapes before Last. Flush the outgoing one first,
    // even when the following load will read the same file.
    pub(crate) fn flush<S: State>(
        &mut self,
        t: &Tape<S>,
        p: &Project,
        files: &Files,
    ) -> Result<(), String> {
        if self.dirty {
            t.write(&files.auto, p)
                .map_err(|e| format!("自动保存失败：{e}"))?;
            self.dirty = false;
        }
        Ok(())
    }
    pub fn act<S: State>(
        &mut self,
        cmd: &str,
        t: &mut Tape<S>,
        p: &Project,
        b: &Rules<S>,
        files: &Files,
    ) -> Result<(), String> {
        self.revision += 1;
        self.cue = "ok".into();
        self.notice.clear();
        let result = self.command(cmd, t, p, b, files);
        if let Err(msg) = &result {
            self.notice = msg.clone();
            self.cue = "error".into()
        }
        self.sync(p, t);
        result
    }
    fn command<S: State>(
        &mut self,
        cmd: &str,
        t: &mut Tape<S>,
        p: &Project,
        b: &Rules<S>,
        files: &Files,
    ) -> Result<(), String> {
        if cmd == "quit" {
            self.quit = true;
            return Ok(());
        }
        if cmd == "mute" {
            self.muted = !self.muted;
            return Ok(());
        }
        if self.page == Time {
            return self.watch(cmd, t);
        }
        let n = cmd.parse::<usize>().ok().and_then(|x| x.checked_sub(1));
        if let Some(i) = n {
            if i >= self.options.len() {
                return Err("没有这个选项".into());
            }
            self.cursor = i
        }
        let ok = cmd == "ok" || n.is_some();
        let i = self.cursor;
        if self.page == Fly && self.options.len() > 8 && matches!(cmd, "left" | "right") {
            let pages = self.options.len().div_ceil(8);
            let page = i / 8;
            self.cursor = 8 * ((page + if cmd == "left" { pages - 1 } else { 1 }) % pages);
            return Ok(());
        }
        if self.page != Play && matches!(cmd, "up" | "left" | "down" | "right") {
            let len = self.options.len().max(1);
            self.cursor = (i + if matches!(cmd, "up" | "left") {
                len - 1
            } else {
                1
            }) % len;
            return Ok(());
        }
        let cmd = match (self.page, ok, i) {
            (Title, true, 0) => "new",
            (Title, true, 1) => "resume",
            (Title, true, 2) => "replay",
            (Title, true, 3) => "help",
            (Title, true, 4) => "quit",
            (Pause, true, _) => [
                "back", "save", "load", "time", "record", "help", "title", "quit",
            ][i],
            (End, true, _) => ["time", "record", "title"][i],
            _ => cmd,
        };
        if cmd == "quit" {
            self.quit = true;
            return Ok(());
        }
        if self.page == Help {
            self.open(self.prior);
            return Ok(());
        }
        if cmd == "help" && matches!(self.page, Play | Pause | Title) {
            self.prior = self.page;
            self.open(Help);
            return Ok(());
        }
        if cmd == "title" && matches!(self.page, Pause | End) {
            self.open(Title);
            return Ok(());
        }
        if matches!(cmd, "load" | "resume" | "replay") || cmd == "new" && self.page == Title {
            self.flush(t, p, files)?;
        }
        if cmd == "load" || cmd == "resume" || cmd == "replay" {
            let path = match cmd {
                "resume" => &files.auto,
                "replay" => &files.export,
                _ => &files.manual,
            };
            if !path.exists() {
                return Err("这里还没有记录".into());
            }
            let loaded = Tape::load(path, p, b)?;
            *t = loaded;
            self.external = cmd == "replay";
            self.dirty = false;
            if self.external {
                self.open(Title);
                self.rewind(t, true)
            } else {
                self.context(&t.now().run);
                self.notice = "已恢复进度".into()
            };
            return Ok(());
        }
        if matches!(self.page, Title | Confirm) {
            match (self.page, cmd) {
                (Title, "new") if files.auto.exists() => self.open(Confirm),
                (Title, "new") | (Confirm, "2") | (Confirm, "ok")
                    if self.page == Title || i == 1 =>
                {
                    *t = Tape::new(p, b)?;
                    self.context(&t.now().run);
                    self.dirty = true;
                    self.external = false
                }
                (Confirm, _) => self.open(Title),
                _ => return Err("请先开始游戏".into()),
            }
            return Ok(());
        }
        let r = &t.now().run;
        match cmd {
            "save" | "record" => {
                let export = cmd == "record";
                t.write(if export { &files.export } else { &files.manual }, p)?;
                self.notice = if export {
                    "已导出分支录像"
                } else {
                    "已保存"
                }
                .into();
                return Ok(());
            }
            "undo" | "redo" => {
                t.cursor = if cmd == "undo" {
                    if t.cursor == 0 {
                        return Err("已经是第一步".into());
                    }
                    t.nodes[t.cursor].parent
                } else {
                    *t.nodes[t.cursor].children.last().ok_or("没有下一步")?
                };
                self.context(&t.now().run);
                self.dirty = true;
                return Ok(());
            }
            "time" => {
                self.rewind(t, false);
                return Ok(());
            }
            "loss" => {
                self.loss = !self.loss;
                return Ok(());
            }
            "details" => {
                self.critical = !self.critical;
                return Ok(());
            }
            "back" if self.page != Shop && self.page != Talk => {
                self.open(match self.page {
                    Play => Pause,
                    End => Title,
                    _ => Play,
                });
                return Ok(());
            }
            _ => {}
        }
        let action = match self.page {
            Play => match cmd {
                "book" | "bag" | "fly" => {
                    if cmd == "fly" && !r.hero.can_fly() {
                        return Err("尚未获得飞行器".into());
                    }
                    self.open(match cmd {
                        "book" => Book,
                        "fly" => Fly,
                        _ => Bag,
                    });
                    return Ok(());
                }
                _ => {
                    let g = p.maps[r.floor].grid;
                    let at = if cmd == "ok" {
                        r.pos
                    } else {
                        g.at(cmd)
                            .or_else(|| g.neighbor(r.pos, cmd))
                            .ok_or("这里不能走")?
                    };
                    Action::Go(at)
                }
            },
            Talk => {
                let scene = &p.scenes[r.scene.as_ref().unwrap()];
                if cmd == "skip" || cmd == "back" {
                    if !scene.choices.is_empty() {
                        self.line = scene.lines.len() - 1;
                        return Ok(());
                    }
                    Action::Continue
                } else if ok {
                    if self.line + 1 < scene.lines.len() {
                        self.line += 1;
                        return Ok(());
                    }
                    if scene.choices.is_empty() {
                        Action::Continue
                    } else {
                        Action::Choose(i)
                    }
                } else {
                    return Err("请先完成对话".into());
                }
            }
            Bag if ok => Action::Use(i),
            Shop if ok => Action::Buy(i),
            Shop if cmd == "back" => Action::Leave,
            Fly if ok => Action::Fly(
                r.rooms
                    .iter()
                    .enumerate()
                    .filter(|(j, m)| m.visited && *j != r.floor)
                    .nth(i)
                    .ok_or("没有可飞行的地图")?
                    .0,
            ),
            Book => {
                match cmd {
                    "atk+" => self.delta_atk += 1,
                    "def+" => self.delta_def += 1,
                    "atk-" => self.delta_atk -= 1,
                    "def-" => self.delta_def -= 1,
                    "reset" => {
                        self.delta_atk = 0;
                        self.delta_def = 0
                    }
                    "book" => self.open(Play),
                    _ => {}
                }
                self.delta_atk = self.delta_atk.clamp(-50, 1000);
                self.delta_def = self.delta_def.clamp(-50, 1000);
                return Ok(());
            }
            Bag if cmd == "bag" => {
                self.open(Play);
                return Ok(());
            }
            Fly if cmd == "fly" => {
                self.open(Play);
                return Ok(());
            }
            _ => return Err("请先关闭当前面板".into()),
        };
        let shop = self.page == Shop;
        let before = r.log.first().cloned();
        self.cue = t.perform(p, b, action)?.into();
        self.dirty = true;
        let r = &t.now().run;
        self.context(r);
        if shop && r.shop {
            self.cursor = i
        }
        if self.page != Talk
            && self.page != End
            && let Some(msg) = r.log.first()
            && Some(msg) != before.as_ref()
        {
            self.notice = msg.clone()
        }
        Ok(())
    }
}
