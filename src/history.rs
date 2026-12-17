//! Parent-linked, append-only play history. Only the root carries full grids.
//! There is no executable input in an imported movie; commands are captions.
use crate::{
    data::{CELLS, Tower},
    game::{Game, Page},
    run::Run,
    save::Saves,
};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct TimelinePlugin;
impl Plugin for TimelinePlugin {
    fn build(&self, app: &mut App) {
        app.world_mut().resource_mut::<Game>().tower.hooks.history = true;
        app.add_systems(PreUpdate, advance);
    }
}
fn advance(mut g: ResMut<Game>, t: Res<Time>) {
    if g.time.player.is_some() {
        g.tick_movie(t.delta_secs());
    }
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Frame {
    pub run: Run,
    pub page: Page,
    pub cursor: usize,
    pub talk: usize,
}
impl Frame {
    pub fn capture(g: &Game) -> Self {
        Self {
            run: g.run.clone(),
            page: g.page,
            cursor: g.cursor,
            talk: g.talk_at,
        }
    }
    pub fn apply(self, g: &mut Game) {
        g.run = self.run;
        g.page = self.page;
        g.cursor = self.cursor;
        g.talk_at = self.talk;
    }
}
#[derive(Serialize, Deserialize)]
pub struct Node {
    pub parent: usize,
    pub frame: Frame,
    pub command: String,
    pub cue: String,
    // Content rules can only consume map cells, never create new ones.
    pub cleared: Vec<usize>,
}
#[derive(Serialize, Deserialize, Default)]
pub struct Tape {
    format: String,
    project: String,
    campaign: String,
    version: String,
    pub author: String,
    pub nodes: Vec<Node>,
    pub head: usize,
    pub tip: usize,
}
impl Tape {
    pub fn new(t: &Tower, agent: bool, frame: Frame) -> Self {
        Self {
            format: "duskbell/tape-1".into(),
            project: t.project.title.clone(),
            campaign: t.campaign.clone(),
            version: t.project.version.clone(),
            author: if agent { "Lumi" } else { "玩家" }.into(),
            nodes: vec![Node {
                parent: 0,
                frame,
                command: "起点".into(),
                cue: String::new(),
                cleared: vec![],
            }],
            head: 0,
            tip: 0,
        }
    }
    pub fn push(&mut self, before: &Run, mut frame: Frame, cmd: &str, cue: &str) {
        let cleared = before
            .grids
            .iter()
            .flatten()
            .zip(frame.run.grids.iter().flatten())
            .enumerate()
            .filter_map(|(i, (a, b))| (a != b).then_some(i))
            .collect();
        frame.run.grids = Vec::new();
        self.nodes.push(Node {
            parent: self.head,
            frame,
            command: cmd.into(),
            cue: cue.into(),
            cleared,
        });
        self.head = self.nodes.len() - 1;
        self.tip = self.head;
    }
    pub fn path(&self, mut tip: usize) -> Vec<usize> {
        let mut path = vec![tip];
        while tip > 0 {
            tip = self.nodes[tip].parent;
            path.push(tip)
        }
        path.reverse();
        path
    }
    pub fn leaves(&self) -> Vec<usize> {
        let mut leaf = vec![true; self.nodes.len()];
        for n in self.nodes.iter().skip(1) {
            leaf[n.parent] = false;
        }
        leaf.iter()
            .enumerate()
            .filter_map(|(i, b)| b.then_some(i))
            .collect()
    }
    pub fn frame(&self, id: usize) -> Frame {
        let mut frame = self.nodes[id].frame.clone();
        if id > 0 {
            frame.run.grids = self.nodes[0].frame.run.grids.clone();
            for row in self.path(id) {
                for &i in &self.nodes[row].cleared {
                    frame.run.grids[i / CELLS][i % CELLS] = '.';
                }
            }
        }
        frame
    }
    pub fn read(path: &Path, t: &Tower) -> Result<Self, String> {
        let bad = "回放损坏或与当前工程、塔版本不匹配";
        if fs::metadata(path).map_err(|_| bad)?.len() > 32 * 1024 * 1024 {
            return Err("回放超过 32 MiB".into());
        }
        let line: Self =
            serde_json::from_slice(&fs::read(path).map_err(|_| bad)?).map_err(|_| bad)?;
        if line.format != "duskbell/tape-1"
            || line.project != t.project.title
            || line.campaign != t.campaign
            || line.version != t.project.version
            || line.tip >= line.nodes.len()
            || line.author.len() > 128
        {
            return Err(bad.into());
        }
        Saves::validate(&line.nodes[0].frame.run, t)?;
        for (i, n) in line.nodes.iter().enumerate() {
            let f = &n.frame;
            if (i == 0 && (n.parent != 0 || !n.cleared.is_empty()))
                || (i > 0 && (n.parent >= i || !f.run.grids.is_empty()))
                || n.cleared.iter().any(|&p| p >= t.floors.len() * CELLS)
                || !matches!(f.page, Page::Play | Page::Shop | Page::Talk | Page::End)
                || f.run.won != (f.page == Page::End)
                || f.cursor > 10000
                || f.talk >= CELLS
                || n.command.len() > 128
                || (!n.cue.is_empty()
                    && !t
                        .project
                        .db
                        .assets
                        .get(&n.cue)
                        .is_some_and(|a| a.kind == "se"))
            {
                return Err(bad.into());
            }
            Saves::validate_stats(&f.run, t)?;
            if f.page == Page::Talk && !matches!(t.floors[f.run.floor].cells()[f.talk], 'W' | 'P') {
                return Err(bad.into());
            }
        }
        if !line.path(line.tip).contains(&line.head) {
            return Err(bad.into());
        }
        Ok(line)
    }
    pub fn write(&self, path: &Path) -> Result<(), String> {
        let data = serde_json::to_vec(self).map_err(|e| e.to_string())?;
        if data.len() > 32 * 1024 * 1024 {
            return Err("时间线超过 32 MiB，进度单独保存".into());
        }
        let tmp = path.with_extension("tmp");
        fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))
            .and_then(|_| fs::write(&tmp, data))
            .and_then(|_| fs::rename(tmp, path))
            .map_err(|e| format!("回放写入失败：{e}"))
    }
}

#[derive(Default)]
pub struct History {
    pub tape: Tape,
    pub player: Option<Playback>,
    pub library: Vec<PathBuf>,
}
pub struct Playback {
    pub live: Frame,
    pub route: Vec<usize>,
    pub branches: Vec<usize>,
    pub pos: usize,
    pub playing: bool,
    pub speed: usize,
    pub elapsed: f32,
    pub trail: Vec<usize>,
    pub crossed: usize,
    pub imported: bool,
    pub confirm: bool,
}
pub const SPEED: [f32; 7] = [0.25, 0.5, 1., 2., 4., 8., 16.];
