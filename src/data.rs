use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, path::Path};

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
}
#[derive(Deserialize)]
pub struct Item(pub String, pub usize, pub String, pub i32);
#[derive(Deserialize, Serialize)]
pub struct Offer(pub String, pub usize, pub String, pub i32, pub i32);
#[derive(Deserialize)]
pub struct Enemy(
    pub String,
    pub usize,
    pub i32,
    pub i32,
    pub i32,
    pub i32,
    pub String,
);
#[derive(Deserialize)]
pub struct Finale {
    pub relic: String,
    pub hint: String,
    pub scene: String,
    pub action: String,
    pub log: String,
    pub back: String,
}
#[derive(Deserialize)]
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
    pub items: BTreeMap<char, Item>,
    pub enemies: BTreeMap<char, Enemy>,
    pub shop: Vec<Offer>,
}
#[derive(Deserialize, Serialize)]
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
    pub book: Book,
    pub floors: Vec<Floor>,
}
fn read<T: serde::de::DeserializeOwned>(file: &Path) -> Result<T, String> {
    let data = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    serde_json::from_slice(&data).map_err(|e| format!("{}: {e}", file.display()))
}
impl Tower {
    pub fn load(campaign: &str) -> Result<Self, String> {
        if campaign.is_empty()
            || !campaign
                .bytes()
                .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'_' | b'-'))
        {
            return Err("塔包名称只允许字母、数字、横线和下划线".into());
        }
        let mut config: serde_json::Map<String, serde_json::Value> =
            read(Path::new("assets/tower.json"))?;
        if campaign != "tower" {
            let extras: serde_json::Map<String, serde_json::Value> =
                read(Path::new(&format!("assets/{campaign}.json")))?;
            config.extend(extras);
        }
        let mut book: Book =
            serde_json::from_value(config.into()).map_err(|e| format!("{campaign}: {e}"))?;
        if let Some(relic) = book.items.get_mut(&'*') {
            relic.0.clone_from(&book.finale.relic);
        }
        let mut floors = Vec::new();
        if book.floors.is_empty() {
            return Err("没有楼层".into());
        }
        if book.items.keys().any(|key| book.enemies.contains_key(key))
            || book
                .items
                .keys()
                .chain(book.enemies.keys())
                .any(|&key| ".#/@<>WPYBRMXx^~".contains(key))
        {
            return Err("道具、敌人和场景符号需要互不重复".into());
        }
        if book.enemies.values().any(|e| {
            e.1 >= 18
                || e.2 <= 0
                || e.3 < 0
                || e.4 < 0
                || e.5 < 0
                || !matches!(e.6.as_str(), "普通" | "首领" | "先攻" | "魔法")
        }) {
            return Err("检查图鉴序号、数值和怪物特性".into());
        }
        if book.shop.len() > 5
            || book
                .items
                .values()
                .any(|v| v.1 >= 32 || crate::rules::label(&v.2) == "未知")
            || book
                .shop
                .iter()
                .any(|o| o.1 >= 32 || o.4 < 0 || crate::rules::label(&o.2) == "未知")
        {
            return Err("检查道具、商店效果和图块编号；商店最多五项".into());
        }
        for (i, id) in book.floors.iter().enumerate() {
            if id.is_empty() || id.contains(['/', '\\', ':']) {
                return Err(format!("无效楼层名：{id}"));
            }
            let floor: Floor = read(&Path::new("assets/floors").join(format!("{id}.json")))?;
            if floor.map.len() != N || floor.map.iter().any(|s| s.chars().count() != N) {
                return Err(format!("{id}: 地图应为 {N} × {N}"));
            }
            if floor.zone >= book.themes.len().min(book.chapters.len()).min(3) {
                return Err(format!("{id}: 章节越界"));
            }
            let grid = floor.cells();
            for &c in &grid {
                if !".#/@<>WPYBRMXx^~".contains(c)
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
            campaign: campaign.into(),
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
