//! Immutable project data and the per-playthrough part of the simulation.
use crate::{
    battle::Enemy,
    gear::{self, Hero},
    grid::{Access, Grid},
};
use bevy::prelude::Resource;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};
#[derive(Deserialize)]
pub struct Scene {
    pub speaker: String,
    pub lines: Vec<String>,
    #[serde(default)]
    pub choices: Vec<String>,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Exit {
    pub floor: usize,
    pub at: usize,
}
#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Room {
    pub ground: Vec<u8>,
    pub objects: Vec<u8>,
    pub visited: bool,
}
impl Room {
    pub fn tile(&self, i: usize) -> u8 {
        if self.objects[i] == 0 {
            self.ground[i]
        } else {
            self.objects[i]
        }
    }
    pub fn access(&self, i: usize) -> Access {
        match self.tile(i) {
            0 | 2 | 8 | 46 => Access::Free,
            1 | 3 | 5 => Access::Wall,
            _ => Access::Target,
        }
    }
}
pub struct Map {
    pub name: String,
    pub goal: String,
    pub bgm: String,
    pub grid: Grid,
    pub start: usize,
    pub exits: BTreeMap<usize, Exit>,
    pub initial: Room,
}
#[derive(Resource)]
pub struct Project {
    pub root: PathBuf,
    pub id: String,
    pub version: u32,
    pub signature: u64,
    pub title: String,
    pub title_music: String,
    pub ending_music: String,
    pub subtitle: String,
    pub en: String,
    pub scenes: BTreeMap<String, Scene>,
    pub maps: Vec<Map>,
    pub enemies: Vec<Enemy>,
    pub start: Hero,
    pub labels: BTreeMap<u8, String>,
    pub help: Vec<String>,
}
impl Project {
    pub fn enemy(&self, tile: u8) -> Option<&Enemy> {
        self.enemies.get(tile.checked_sub(32)? as usize)
    }
    pub fn label(&self, tile: u8) -> &str {
        if let Some(s) = self.labels.get(&tile) {
            return s;
        }
        if let Some(e) = self.enemy(tile) {
            return &e.name;
        }
        match tile {
            0 | 2 => "地面",
            1 | 3 => "墙壁",
            4 => "危险地形 · 生命 −12",
            5 => "水域",
            6 => "裂墙 · 消耗镐",
            7 => "可推动",
            8 => "压板",
            9 => "开关",
            10 => "传送",
            11 => "上楼",
            12 => "下楼",
            13 => "交谈",
            14 => "商店",
            15 => "玩家",
            16 => "黄门",
            17 => "蓝门",
            18..=31 => gear::label(tile),
            44 => "调查",
            45 => "屏障",
            46 => "已激活",
            47 => "目标",
            _ => "未定义",
        }
    }
}
#[derive(Clone, PartialEq, Debug, Serialize)]
pub struct Run {
    pub hero: Hero,
    pub floor: usize,
    pub pos: usize,
    pub rooms: Vec<Room>,
    pub steps: usize,
    pub fights: usize,
    pub scene: Option<String>,
    pub end: Option<String>,
    pub shop: bool,
    pub badge: String,
    pub hint: String,
    pub log: Vec<String>,
}
impl Run {
    pub fn new(p: &Project) -> Self {
        let mut rooms: Vec<_> = p.maps.iter().map(|m| m.initial.clone()).collect();
        rooms[0].visited = true;
        Self {
            hero: p.start.clone(),
            floor: 0,
            pos: p.maps[0].start,
            rooms,
            steps: 0,
            fights: 0,
            scene: None,
            end: None,
            shop: false,
            badge: String::new(),
            hint: String::new(),
            log: vec![],
        }
    }
    pub fn log(&mut self, s: impl Into<String>) {
        self.log.insert(0, s.into());
        self.log.truncate(12);
    }
    pub fn room(&self) -> &Room {
        &self.rooms[self.floor]
    }
    pub fn path(&self, p: &Project, to: usize) -> Option<Vec<usize>> {
        p.maps[self.floor]
            .grid
            .path(self.pos, to, |i| self.room().access(i))
    }
    pub fn monsters(&self) -> Vec<u8> {
        let mut v: Vec<_> = self
            .room()
            .objects
            .iter()
            .copied()
            .filter(|i| (32..=43).contains(i))
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}
/// Requests are serialisable. Facts report what actually occurred. Presentation
/// consumes the resulting scene only after a complete, successful transaction.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Action {
    Go(usize),
    Use(usize),
    Buy(usize),
    Leave,
    Fly(usize),
    Choose(usize),
    Continue,
}
#[derive(Clone, PartialEq, Debug, Serialize)]
pub enum Fact {
    Enter { first: bool },
    Interact { tile: u8, at: usize },
    Defeated { tile: u8, at: usize },
    Picked { tile: u8, at: usize },
    Opened { tile: u8, at: usize },
    Pushed { to: usize },
    Moved { from: usize, to: usize },
    Choice { scene: String, option: usize },
    Used(usize),
    Bought(usize),
    Closed,
}
