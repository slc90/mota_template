//! An append-only input tree. Keep materialised snapshots in memory only; importing
//! a tape rebuilds every branch through the regular resolver and checks its digest.
use crate::{rules::*, turn::Outcome, world::*};
use bevy::prelude::Component;
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::Path};
#[derive(Serialize, Deserialize, Clone)]
struct Record {
    parent: usize,
    action: Action,
    digest: u64,
}
#[derive(Serialize, Deserialize)]
struct File {
    format: u32,
    id: String,
    version: u32,
    signature: u64,
    initial: u64,
    cursor: usize,
    records: Vec<Record>,
}
pub struct Node<S> {
    pub state: Snapshot<S>,
    pub trace: Vec<Trace>,
    pub parent: usize,
    pub children: Vec<usize>,
    pub label: String,
    pub cue: &'static str,
}
#[derive(Component)]
pub struct Tape<S: State> {
    pub nodes: Vec<Node<S>>,
    pub cursor: usize,
    initial: u64,
    records: Vec<Record>,
    limit: usize,
}
fn digest(s: &impl Serialize) -> Result<u64, String> {
    let bytes = serde_json::to_vec(s).map_err(|e| e.to_string())?;
    Ok(bytes.into_iter().fold(0xcbf29ce484222325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    }))
}
fn label(p: &Project, r: &Run, a: &Action) -> String {
    match *a {
        Action::Go(i) => {
            let m = &p.maps[r.floor];
            format!(
                "{:02} · {}  {}",
                r.floor + 1,
                m.grid.name(i),
                p.label(r.room().tile(i))
            )
        }
        Action::Use(i) => format!("背包 {}", i + 1),
        Action::Buy(i) => format!("购买 {}", i + 1),
        Action::Choose(i) => format!("选择 {}", i + 1),
        Action::Continue => "对话完毕".into(),
        Action::Leave => "离店".into(),
        Action::Fly(i) => format!("飞往 {}", i + 1),
    }
}
impl<S: State> Tape<S> {
    pub fn new(p: &Project, rules: &Rules<S>) -> Result<Self, String> {
        let Outcome { state, trace, cue } = rules.start(p)?;
        let initial = digest(&state)?;
        let cost = p.maps.iter().map(|m| m.grid.area() * 2 + 64).sum::<usize>() + 2048;
        Ok(Self {
            nodes: vec![Node {
                state,
                trace,
                parent: 0,
                children: vec![],
                label: "起点".into(),
                cue,
            }],
            cursor: 0,
            records: vec![],
            initial,
            limit: (80 * 1024 * 1024 / cost).min(16384),
        })
    }
    pub fn now(&self) -> &Snapshot<S> {
        &self.nodes[self.cursor].state
    }
    pub fn perform(
        &mut self,
        p: &Project,
        rules: &Rules<S>,
        action: Action,
    ) -> Result<&'static str, String> {
        if let Some(&n) = self.nodes[self.cursor]
            .children
            .iter()
            .find(|&&n| self.records[n - 1].action == action)
        {
            self.cursor = n;
            return Ok(self.nodes[n].cue);
        }
        if self.nodes.len() >= self.limit {
            return Err("时间线已满，请导出录像".into());
        }
        let Outcome { state, trace, cue } = rules.turn(p, self.now(), &action)?;
        let label = label(p, &self.now().run, &action);
        let parent = self.cursor;
        self.records.push(Record {
            parent,
            action,
            digest: digest(&state)?,
        });
        self.cursor = self.nodes.len();
        self.nodes[parent].children.push(self.cursor);
        self.nodes.push(Node {
            state,
            trace,
            parent,
            children: vec![],
            label,
            cue,
        });
        Ok(cue)
    }
    pub fn path(&self, mut n: usize) -> Vec<usize> {
        let mut list = vec![n];
        while n != 0 {
            n = self.nodes[n].parent;
            list.push(n)
        }
        list.reverse();
        list
    }
    pub fn tail(&self, mut n: usize) -> usize {
        while let Some(&c) = self.nodes[n].children.last() {
            n = c
        }
        n
    }
    pub fn leaves(&self) -> Vec<usize> {
        self.nodes
            .iter()
            .enumerate()
            .filter_map(|(i, n)| n.children.is_empty().then_some(i))
            .collect()
    }
    pub fn trace(&self) -> Vec<Trace> {
        let mut v: Vec<_> = self
            .path(self.cursor)
            .into_iter()
            .rev()
            .flat_map(|i| self.nodes[i].trace.iter().rev())
            .take(256)
            .cloned()
            .collect();
        v.reverse();
        v
    }
    pub fn load(path: &Path, p: &Project, rules: &Rules<S>) -> Result<Self, String> {
        let err = |e: std::io::Error| e.to_string();
        if fs::metadata(path).map_err(err)?.len() > 8 * 1024 * 1024 {
            return Err("录像文件过大".into());
        }
        let file: File =
            serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(|e| e.to_string())?;
        let mut tape = Self::new(p, rules)?;
        if file.format != 3
            || file.id != p.id
            || file.version != p.version
            || file.signature != p.signature
            || file.initial != tape.initial
        {
            return Err("录像与当前工程数据或规则版本不一致".into());
        }
        if file.cursor > file.records.len() || file.records.len() >= tape.limit {
            return Err("录像长度或游标无效".into());
        }
        for (i, rec) in file.records.into_iter().enumerate() {
            if rec.parent > i {
                return Err("录像父节点无效".into());
            }
            tape.cursor = rec.parent;
            tape.perform(p, rules, rec.action)
                .map_err(|e| format!("节点 {}：{e}", i + 1))?;
            if tape.cursor != i + 1 || tape.records[i].digest != rec.digest {
                return Err(format!("第 {} 步和记录出现分歧", i + 1));
            }
        }
        tape.cursor = file.cursor;
        Ok(tape)
    }
    pub fn write(&self, path: &Path, p: &Project) -> Result<(), String> {
        let data = File {
            format: 3,
            id: p.id.clone(),
            version: p.version,
            signature: p.signature,
            initial: self.initial,
            cursor: self.cursor,
            records: self.records.clone(),
        };
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir)?
            }
            let tmp = path.with_extension("mtr.tmp");
            let mut f = fs::File::create(&tmp)?;
            serde_json::to_writer(&mut f, &data)?;
            f.flush()?;
            drop(f);
            fs::rename(tmp, path)
        };
        write().map_err(|e| e.to_string())
    }
}
