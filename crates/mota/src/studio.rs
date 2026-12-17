//! Read-only navigation. No simulation requests are issued by the inspector.
use crate::{
    paint::*,
    rules::{RuleInfo, Trace},
    world::{Project, Run},
};
use bevy::prelude::Component;
use std::collections::BTreeSet;

mod atlas;
mod catalog;
mod layout;
mod references;
use layout::*;

const TABS: [&str; 7] = [
    "全塔连线",
    "地图定位",
    "规则依赖",
    "运行轨迹",
    "数据库",
    "引用诊断",
    "音频预听",
];
const KINDS: [&str; 5] = ["敌人", "图块", "段落", "帮助", "工程"];
const ROWS: usize = 10;

#[derive(Default, Clone, Copy, PartialEq)]
struct View {
    tab: usize,
    floor: usize,
    at: Option<usize>,
    initial: bool,
    kind: usize,
    refs: Option<usize>,
    row: usize,
    page: usize,
}

#[derive(Component, Default)]
pub struct Studio {
    pub preview: String,
    pub cue: String,
    pub quit: bool,
    view: View,
    history: Vec<View>,
    audio: Vec<String>,
}

struct Source<'a> {
    p: &'a Project,
    r: &'a Run,
    info: &'a [RuleInfo],
    trace: &'a [Trace],
    audio: &'a [String],
}

fn music(p: &Project, id: &str) -> bool {
    p.title_music == id
        || p.ending_music == id
        || p.maps.iter().any(|m| m.bgm == id)
        || id.len() == 1 && id.as_bytes()[0].is_ascii_alphabetic()
}

fn in_scope(rule: &RuleInfo, f: usize) -> bool {
    rule.floors.is_empty() || rule.floors.contains(&f)
}

fn cell(f: usize, i: usize) -> String {
    format!("cell:{f}:{i}")
}

impl View {
    fn location(self, p: &Project) -> usize {
        self.at.unwrap_or(p.maps[self.floor].start)
    }

    fn open(&mut self, tab: usize, row: usize) {
        self.tab = tab;
        self.refs = None;
        self.row = row;
        self.page = 0;
    }

    fn content(self, s: &Source) -> Book {
        let mut b = Book::new(self.row);
        match self.tab {
            0 | 1 => self.map_details(s, &mut b.doc),
            2 => s.rules(&mut b),
            3 => s.timeline(&mut b),
            4 => s.database(self.kind, self.refs, &mut b),
            5 => s.check(&mut b),
            _ => s.sounds(&mut b),
        }
        b
    }
}

impl Studio {
    fn refresh_audio(&mut self, p: &Project) {
        self.audio = std::fs::read_dir(p.root.join("audio"))
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
            .filter_map(|e| e.file_name().into_string().ok())
            .filter_map(|n| {
                n.strip_suffix(".wav")
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
            })
            .collect();
        self.audio.sort_by_key(|id| (!music(p, id), id.clone()));
    }

    pub fn draw(&self, a: &mut Art, p: &Project, r: &Run, info: &[RuleInfo], trace: &[Trace]) {
        let s = Source {
            p,
            r,
            info,
            trace,
            audio: &self.audio,
        };
        let v = self.view;
        self.header(a, &s);
        let mut b = v.content(&s);
        // An externally refreshed replay can be shorter than the old selection.
        if v.row >= b.total && b.total > 0 {
            b = View {
                row: b.total - 1,
                ..v
            }
            .content(&s);
        }
        match v.tab {
            0 => v.graph(a, &s),
            1 => v.grid(a, &s),
            _ => b.list(a, v),
        }
        b.doc.paint(a, v);
    }

    pub fn act(
        &mut self,
        cmd: &str,
        p: &Project,
        r: &Run,
        info: &[RuleInfo],
        trace: &[Trace],
    ) -> Result<(), String> {
        let old = self.view;
        let mut v = old;
        let mut remember = false;
        let mut parts = cmd.split(':');
        let op = parts.next().unwrap_or_default();
        let mut number = || {
            parts
                .next()
                .and_then(|x| x.parse::<usize>().ok())
                .ok_or("无效的定位参数")
        };
        let s = Source {
            p,
            r,
            info,
            trace,
            audio: &self.audio,
        };
        let m = &p.maps[v.floor];
        match op {
            "quit" => self.quit = true,
            "back" => v = self.history.pop().unwrap_or_default(),
            "stop" => {
                self.preview.clear();
                self.cue.clear();
            }
            "rescan" => {
                self.refresh_audio(p);
                v.row = 0;
                v.page = 0;
            }
            "track" => {
                let map = p.maps.get(number()?).ok_or("楼层不存在")?;
                self.refresh_audio(p);
                let i = self
                    .audio
                    .iter()
                    .position(|id| id == &map.bgm)
                    .ok_or("未找到对应音乐，请检查引用诊断")?;
                v.open(6, i);
                remember = true;
            }
            "play" => {
                let id = self.audio.get(number()?).ok_or("音频目录已变化")?;
                if music(p, id) {
                    self.preview.clone_from(id);
                } else {
                    self.cue.clone_from(id);
                }
            }
            "tab" | "view" => {
                let t = if op == "tab" {
                    (v.tab + 1) % TABS.len()
                } else {
                    number()?
                };
                if t >= TABS.len() {
                    return Err("未知视图".into());
                }
                if t != v.tab {
                    v.open(t, 0);
                    remember = true;
                }
            }
            "kind" => {
                let kind = number()?;
                if kind >= KINDS.len() {
                    return Err("未知分类".into());
                }
                v.kind = kind;
                v.open(4, 0);
            }
            "rule" | "event" | "sound" | "enemy" | "tile" => {
                let n = number()?;
                match op {
                    "rule" => v.open(2, n),
                    "event" => v.open(3, n),
                    "sound" => v.open(6, n),
                    "enemy" => {
                        v.kind = 0;
                        v.open(4, n);
                    }
                    _ => {
                        v.kind = 1;
                        let i = s
                            .tiles()
                            .iter()
                            .position(|&t| t as usize == n)
                            .ok_or("未找到图块")?;
                        v.open(4, i);
                    }
                }
                remember = true;
            }
            "floor" | "cell" | "focus" => {
                let f = number()?;
                let map = p.maps.get(f).ok_or("地图超出范围")?;
                if op != "floor" {
                    let i = number()?;
                    if i >= map.grid.area() {
                        return Err("坐标超出范围".into());
                    }
                    v.at = Some(i);
                    v.open(1, 0);
                    remember = op == "cell";
                } else if f != v.floor {
                    v.at = None;
                }
                v.floor = f;
                v.page = 0;
            }
            "layer" => {
                v.initial = !v.initial;
                v.page = 0;
            }
            "refs" => {
                let floor = number()?;
                if floor >= p.maps.len() {
                    return Err("地图超出范围".into());
                }
                v.refs = Some(floor);
                v.page = 0;
                remember = true;
            }
            "page" => v.page = number()?,
            "ok" if v.tab == 0 => {
                v.open(1, 0);
                remember = true;
            }
            "ok" => {
                let mut b = v.content(&s);
                if b.total > 0 && v.row >= b.total {
                    b = View {
                        row: b.total - 1,
                        ..v
                    }
                    .content(&s);
                }
                if let Some(link) = b.doc.primary() {
                    return self.act(link, p, r, info, trace);
                }
            }
            "up" | "down" | "left" | "right" if v.tab == 1 => {
                if let Some(at) = m.grid.neighbor(v.location(p), op) {
                    v.at = Some(at);
                    v.page = 0;
                }
            }
            "up" | "down" | "left" | "right" if v.tab == 0 => {
                let n = p.maps.len();
                let cols = atlas::columns(n);
                let i = match op {
                    "up" => v.floor.saturating_sub(cols),
                    "down" => (v.floor + cols).min(n - 1),
                    "left" => v.floor.saturating_sub(1),
                    _ => (v.floor + 1).min(n - 1),
                };
                if i != v.floor {
                    v.floor = i;
                    v.at = None;
                    v.page = 0;
                }
            }
            "up" | "down" | "left" | "right" | "row" => {
                let last = v.content(&s).total.saturating_sub(1);
                let i = v.row.min(last);
                if (op == "left" && i < ROWS) || (op == "right" && i / ROWS == last / ROWS) {
                    return Ok(());
                }
                v.row = match op {
                    "up" => i.saturating_sub(1),
                    "down" => i + 1,
                    "left" => i.saturating_sub(ROWS),
                    "right" => i + ROWS,
                    _ => number()?,
                }
                .min(last);
                v.refs = None;
                v.page = 0;
            }
            _ => return Err("未知查看器操作".into()),
        }
        if matches!(v.tab, 5 | 6) && v.tab != old.tab && op != "track" {
            self.refresh_audio(p);
        }
        if remember && old != v {
            if self.history.len() >= 64 {
                self.history.remove(0);
            }
            self.history.push(old);
        }
        self.view = v;
        Ok(())
    }
}
