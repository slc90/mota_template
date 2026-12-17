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
pub struct Book {
    pub title: String,
    pub version: String,
    pub floors: Vec<String>,
    pub chapters: Vec<String>,
    pub themes: Vec<String>,
    pub start: Hero,
    pub items: BTreeMap<char, Item>,
    pub enemies: BTreeMap<char, Enemy>,
    pub shop: Vec<Offer>,
}
#[derive(Deserialize)]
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
    pub book: Book,
    pub floors: Vec<Floor>,
}
fn read<T: serde::de::DeserializeOwned>(file: &Path) -> Result<T, String> {
    let data = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    serde_json::from_slice(&data).map_err(|e| format!("{}: {e}", file.display()))
}
impl Tower {
    pub fn load() -> Result<Self, String> {
        let book: Book = read(Path::new("assets/tower.json"))?;
        let mut floors = Vec::new();
        if book.floors.is_empty() {
            return Err("没有楼层".into());
        }
        for (i, id) in book.floors.iter().enumerate() {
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
                || floor.gifts.iter().any(|k| !book.items.contains_key(k))
                || floor.gifts.len() > 2
            {
                return Err(format!("{id}: 检查传送阵、机关或赠礼"));
            }
            floors.push(floor);
        }
        Ok(Self { book, floors })
    }
    pub fn bells(&self) -> i32 {
        self.floors
            .iter()
            .map(|f| f.cells().iter().filter(|&&v| v == '*').count() as i32)
            .sum()
    }
}
