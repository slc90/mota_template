use crate::project::{Project, json, read, unique, valid_id};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};

pub(crate) const SCENE: &str = ".#/@<>WPYBRMXx^~";

pub const N: usize = 11;
pub const CELLS: usize = N * N;
pub fn xy(i: usize) -> (usize, usize) {
    (i % N, i / N)
}
pub fn index(x: usize, y: usize) -> Option<usize> {
    (x < N && y < N).then(|| x + y * N)
}
pub fn adjacent(i: usize) -> impl Iterator<Item = usize> {
    let (x, y) = xy(i);
    [
        index(x, y.wrapping_sub(1)),
        index(x.wrapping_sub(1), y),
        index(x + 1, y),
        index(x, y + 1),
    ]
    .into_iter()
    .flatten()
}

#[derive(Clone, Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Hero {
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub gold: i32,
    pub keys: [i32; 3],
    #[serde(default)]
    pub pick: i32,
    #[serde(default)]
    pub bread: i32,
    #[serde(default)]
    pub bell: i32,
    #[serde(default)]
    pub sword: i32,
    #[serde(default)]
    pub shield: i32,
    #[serde(default)]
    pub mdef: i32,
    #[serde(default)]
    pub matk: i32,
    #[serde(default)]
    pub poison: i32,
    #[serde(default)]
    pub weak: i32,
    #[serde(default)]
    pub curse: i32,
}
#[derive(Clone, Deserialize, Serialize)]
pub struct Item(pub String, pub usize, pub String, pub i32);
#[derive(Clone, Deserialize, Serialize)]
pub struct Offer(pub String, pub usize, pub String, pub i32, pub i32);
#[derive(Clone, Deserialize, Serialize)]
pub struct Enemy(
    pub String,
    pub usize,
    pub i32,
    pub i32,
    pub i32,
    pub i32,
    pub String,
);
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Finale {
    pub relic: String,
    pub hint: String,
    pub scene: String,
    pub action: String,
    pub log: String,
    pub back: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Book {
    pub title: String,
    pub subtitle: String,
    pub finale: Finale,
    pub ending: [String; 2],
    pub complete: [String; 2],
    pub version: String,
    pub floors: Vec<String>,
    pub chapters: Vec<String>,
    pub themes: Vec<String>,
    pub start: Hero,
    #[serde(default = "standard_shop")]
    pub shop_id: String,
    #[serde(skip)]
    pub items: BTreeMap<char, Item>,
    #[serde(skip)]
    pub enemies: BTreeMap<char, Enemy>,
    #[serde(skip)]
    pub shop: Vec<Offer>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Floor {
    pub name: String,
    pub zone: usize,
    pub intro: String,
    pub hint: String,
    pub map: Vec<String>,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub talk: String,
    #[serde(default)]
    pub gifts: Vec<char>,
    #[serde(default)]
    pub after: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub bgm: String,
    #[serde(
        default,
        deserialize_with = "unique",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub events: BTreeMap<String, String>,
}
impl Floor {
    pub fn cells(&self) -> Vec<char> {
        self.map.iter().flat_map(|s| s.chars()).collect()
    }
    pub fn find(&self, c: char) -> Option<usize> {
        self.map.iter().flat_map(|s| s.chars()).position(|k| k == c)
    }
    pub fn landing(&self) -> usize {
        self.find('<').or_else(|| self.find('@')).unwrap()
    }
}
pub struct Tower {
    pub campaign: String,
    pub project: Project,
    pub hooks: crate::core::Hooks,
    pub book: Book,
    pub floors: Vec<Floor>,
}
fn standard_shop() -> String {
    "standard".into()
}
impl Tower {
    pub fn load(campaign: &str) -> Result<Self, String> {
        Self::open("assets/Duskbell.mota", campaign)
    }
    pub fn open(path: impl AsRef<Path>, campaign: &str) -> Result<Self, String> {
        let project = Project::open(path.as_ref())?;
        let root = project.path.parent().unwrap_or(Path::new("."));
        let campaign = if campaign.is_empty() {
            project.default.clone()
        } else {
            campaign.to_owned()
        };
        let file = project
            .towers
            .get(&campaign)
            .ok_or_else(|| format!("当前工程未登记塔：{campaign}"))?;
        let mut book: Book = read(&root.join(json(file)?))?;
        let db = &project.db;
        book.items.clone_from(&db.items);
        book.enemies.clone_from(&db.enemies);
        book.shop = db
            .shops
            .get(&book.shop_id)
            .ok_or_else(|| format!("{campaign}：商店 {} 不存在", book.shop_id))?
            .clone();
        if let Some(relic) = book.items.get_mut(&'*') {
            relic.0.clone_from(&book.finale.relic);
        }
        let h = &book.start;
        if h.hp <= 0
            || [
                h.atk, h.def, h.gold, h.pick, h.bread, h.bell, h.sword, h.shield, h.matk, h.mdef,
                h.poison, h.weak, h.curse,
            ]
            .iter()
            .chain(&h.keys)
            .any(|&n| n < 0)
        {
            return Err(format!(
                "{campaign}：初始生命必须大于零，其他初始属性不能为负"
            ));
        }
        if book.title.trim().is_empty() || book.version.trim().is_empty() || book.floors.is_empty()
        {
            return Err(format!("{campaign}：需要塔名、存档版本与楼层"));
        }
        if !(1..=3).contains(&book.chapters.len())
            || book.chapters.len() != book.themes.len()
            || book.themes.iter().any(|id| !db.music(id))
        {
            return Err(format!(
                "{campaign}：需 1–3 个章节，每章指定一个有效的音乐 ID"
            ));
        }
        let mut floors = Vec::new();
        let mut ids = BTreeSet::new();
        for (i, id) in book.floors.iter().enumerate() {
            if !valid_id(id) || !ids.insert(id.to_ascii_lowercase()) {
                return Err(format!("无效或重复楼层 ID：{id}"));
            }
            let floor: Floor = read(&root.join(json(&format!("floors/{id}.json"))?))?;
            if !floor.bgm.is_empty() && !db.music(&floor.bgm) {
                return Err(format!("{id}：未知配乐 {}", floor.bgm));
            }
            if floor.map.len() != N || floor.map.iter().any(|s| s.chars().count() != N) {
                return Err(format!("{id}: 地图应为 {N} × {N}"));
            }
            if floor.zone >= book.themes.len().min(book.chapters.len()).min(3) {
                return Err(format!("{id}: 章节越界"));
            }
            let grid = floor.cells();
            for &c in &grid {
                if !SCENE.contains(c)
                    && !book.enemies.contains_key(&c)
                    && !book.items.contains_key(&c)
                {
                    return Err(format!("{id}: 未定义的格子 {c}"));
                }
            }
            let count = |c: char| grid.iter().filter(|&&v| v == c).count();
            if count('@') != usize::from(i == 0)
                || count('<') != usize::from(i > 0)
                || count('>') != usize::from(i + 1 < book.floors.len())
            {
                return Err(format!("{id}: 出生点或楼梯没有正确配对"));
            }
            if !matches!(count('~'), 0 | 2)
                || ((count('x') + count('X') > 0) && floor.link.is_empty())
                || (count('W') + count('P') > 0 && floor.talk.trim().is_empty())
                || floor.gifts.iter().any(|k| !book.items.contains_key(k))
                || floor.gifts.len() > 2
            {
                return Err(format!("{id}: 检查传送阵、机关或赠礼"));
            }
            for (pos, key) in &floor.events {
                let ev = db
                    .events
                    .get(key)
                    .ok_or_else(|| format!("{id} · {pos}：未知公共事件 {key}"))?;
                let valid = if ev.when == "arrive" {
                    pos == "enter"
                } else {
                    crate::run::square(pos).is_some_and(|n| {
                        crate::run::coord(n) == *pos
                            && match ev.when.as_str() {
                                "battle" => book.enemies.contains_key(&grid[n]),
                                "pickup" => book.items.contains_key(&grid[n]),
                                "step" => true,
                                _ => false,
                            }
                    })
                };
                if !valid {
                    return Err(format!(
                        "{id} · {pos}：位置或格子与公共事件 {key} 的 {} 触发方式不符",
                        ev.when
                    ));
                }
            }
            floors.push(floor);
        }
        for floor in &floors {
            for (here, elsewhere) in [('X', 'x'), ('x', 'X')] {
                if floor.find(here).is_some()
                    && !floors
                        .iter()
                        .any(|r| r.link == floor.link && r.find(elsewhere).is_some())
                {
                    return Err(format!(
                        "{} · {}：找不到匹配的 {}",
                        floor.name, floor.link, elsewhere
                    ));
                }
            }
        }
        Ok(Self {
            campaign,
            project,
            hooks: Default::default(),
            book,
            floors,
        })
    }
    pub fn bells(&self) -> i32 {
        self.floors
            .iter()
            .map(|f| f.cells().iter().filter(|&&v| v == '*').count() as i32)
            .sum()
    }
}
