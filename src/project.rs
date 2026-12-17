//! The .mota manifest selects a shared database and independent game files.
use crate::data::{Enemy, Item, Offer};
use serde::{
    Deserialize, Serialize,
    de::{self, DeserializeOwned, MapAccess, Visitor},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    marker::PhantomData,
    path::{Path, PathBuf},
};

type Table<T> = BTreeMap<String, T>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u32,
    title: String,
    version: String,
    default: String,
    #[serde(deserialize_with = "unique")]
    towers: Table<String>,
    plugins: Vec<String>,
    database: Files,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Files {
    actors: String,
    equipment: String,
    statuses: String,
    events: String,
    assets: String,
    enemies: String,
    items: String,
    shops: String,
}
#[derive(Serialize)]
pub struct Project {
    pub path: PathBuf,
    pub title: String,
    pub version: String,
    pub default: String,
    pub towers: Table<String>,
    pub plugins: Vec<String>,
    pub db: Database,
    #[serde(skip)]
    pub labels: BTreeMap<String, String>,
}
#[derive(Serialize)]
pub struct Database {
    pub actors: Table<Actor>,
    pub equipment: Table<Equipment>,
    pub statuses: Table<Status>,
    pub events: Table<CommonEvent>,
    pub assets: Table<Asset>,
    pub shops: Table<Vec<Offer>>,
    pub enemies: BTreeMap<char, Enemy>,
    pub items: BTreeMap<char, Item>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Actor {
    pub name: String,
    pub symbol: char,
    pub index: usize,
    pub desc: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Equipment {
    pub name: String,
    pub item: char,
    pub desc: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Status {
    pub name: String,
    pub desc: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Asset {
    pub name: String,
    pub kind: String,
    pub index: usize,
    pub path: String,
    pub source: String,
    pub license: String,
}
fn yes() -> bool {
    true
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CommonEvent {
    pub name: String,
    pub when: String,
    pub text: String,
    #[serde(default)]
    pub effect: String,
    #[serde(default)]
    pub amount: i32,
    #[serde(default = "yes")]
    pub once: bool,
    #[serde(default)]
    pub cue: String,
}

// Do not let duplicate object keys silently replace one map cell, event or ID.
pub(crate) fn unique<'de, D, K, V>(d: D) -> Result<BTreeMap<K, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    K: Ord + fmt::Display + Deserialize<'de>,
    V: Deserialize<'de>,
{
    struct Entries<K, V>(PhantomData<(K, V)>);
    impl<'de, K: Ord + fmt::Display + Deserialize<'de>, V: Deserialize<'de>> Visitor<'de>
        for Entries<K, V>
    {
        type Value = BTreeMap<K, V>;
        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("以唯一 ID 为键的对象")
        }
        fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
            let mut rows = BTreeMap::new();
            while let Some(key) = map.next_key::<K>()? {
                if rows.contains_key(&key) {
                    return Err(de::Error::custom(format!("重复 ID：{key}")));
                }
                rows.insert(key, map.next_value()?);
            }
            Ok(rows)
        }
    }
    d.deserialize_map(Entries(PhantomData))
}

pub(crate) fn valid_id(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|v| v.is_ascii_alphanumeric() || matches!(v, b'_' | b'-'))
}
pub(crate) fn read<T: DeserializeOwned>(file: &Path) -> Result<T, String> {
    let data = fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
    serde_json::from_slice(&data).map_err(|e| format!("{}: {e}", file.display()))
}
// All database references are relative to the selected manifest.
fn check_path(s: &str) -> Result<(), String> {
    if s.contains([':', '\\'])
        || s.split('/')
            .any(|p| p.is_empty() || p.ends_with(['.', ' ']))
    {
        return Err(format!("无效资源路径：{s}"));
    }
    Ok(())
}
pub(crate) fn json(s: &str) -> Result<PathBuf, String> {
    check_path(s)?;
    if !s.ends_with(".json") {
        return Err(format!("需要 JSON 文件：{s}"));
    }
    Ok(PathBuf::from(s))
}
fn table<K: DeserializeOwned + Ord + fmt::Display, T: DeserializeOwned>(
    root: &Path,
    name: &str,
) -> Result<BTreeMap<K, T>, String> {
    #[derive(Deserialize)]
    #[serde(
        transparent,
        bound(deserialize = "K:DeserializeOwned+Ord+fmt::Display,T:DeserializeOwned")
    )]
    struct Rows<K, T>(#[serde(deserialize_with = "unique")] BTreeMap<K, T>);
    let rows: Rows<K, T> = read(&root.join(json(name)?))?;
    Ok(rows.0)
}
impl Project {
    pub fn open(path: &Path) -> Result<Self, String> {
        let m: Manifest = read(path)?;
        let root = path.parent().unwrap_or(Path::new("."));
        if m.format != 1
            || m.title.trim().is_empty()
            || m.version.trim().is_empty()
            || !m.towers.contains_key(&m.default)
        {
            return Err("检查工程 format (1)、标题、版本与默认塔 ID".into());
        }
        for (id, file) in &m.towers {
            if !valid_id(id) {
                return Err(format!("无效塔 ID：{id}"));
            }
            json(file)?;
        }
        let mut seen = BTreeSet::new();
        for p in &m.plugins {
            if !matches!(
                p.as_str(),
                "combat" | "story" | "inventory" | "music" | "history"
            ) || !seen.insert(p)
            {
                return Err(format!("未知或重复插件：{p}"));
            }
        }
        let files = m.database;
        let db = Database {
            actors: table(root, &files.actors)?,
            equipment: table(root, &files.equipment)?,
            statuses: table(root, &files.statuses)?,
            events: table(root, &files.events)?,
            assets: table(root, &files.assets)?,
            shops: table(root, &files.shops)?,
            items: table(root, &files.items)?,
            enemies: table(root, &files.enemies)?,
        };
        db.validate(root)?;
        #[derive(Deserialize)]
        struct Summary {
            title: String,
            floors: Vec<String>,
        }
        let labels = m
            .towers
            .iter()
            .map(|(id, name)| {
                let text = read::<Summary>(&root.join(name))
                    .map(|v| format!("{}  ·  {} 层", v.title, v.floors.len()))
                    .unwrap_or_else(|_| "未能读取塔文件".into());
                (id.clone(), text)
            })
            .collect();
        Ok(Self {
            labels,
            path: path.into(),
            title: m.title,
            version: m.version,
            default: m.default,
            towers: m.towers,
            plugins: m.plugins,
            db,
        })
    }
}

impl Database {
    pub fn music(&self, id: &str) -> bool {
        self.assets.get(id).is_some_and(|a| a.kind == "bgm")
    }
    fn validate(&self, root: &Path) -> Result<(), String> {
        for id in self
            .actors
            .keys()
            .chain(self.equipment.keys())
            .chain(self.statuses.keys())
            .chain(self.events.keys())
            .chain(self.assets.keys())
            .chain(self.shops.keys())
        {
            if !valid_id(id) {
                return Err(format!("无效数据库 ID：{id}"));
            }
        }
        self.validate_assets(root)?;
        for (&symbol, item) in &self.items {
            if item.0.trim().is_empty()
                || item.1 >= 64
                || !valid_effect(&item.2, item.3)
                || self.enemies.contains_key(&symbol)
            {
                return Err(format!("道具 {symbol}：检查符号冲突、名称、图块与效果"));
            }
        }
        for (&symbol, e) in &self.enemies {
            if e.0.trim().is_empty()
                || e.1 >= 30
                || e.2 <= 0
                || e.3 < 0
                || e.4 < 0
                || e.5 < 0
                || !crate::combat::valid(&e.6)
            {
                return Err(format!("敌人 {symbol}：检查名称、图集、数值或技能 {}", e.6));
            }
        }
        for &key in self.items.keys().chain(self.enemies.keys()) {
            if key.is_control() || key.is_whitespace() || crate::data::SCENE.contains(key) {
                return Err(format!("场景保留符号：{key}"));
            }
        }
        for (id, offers) in &self.shops {
            if !(1..=5).contains(&offers.len())
                || offers.iter().any(|o| {
                    o.0.trim().is_empty() || o.1 >= 64 || o.4 < 0 || !valid_effect(&o.2, o.3)
                })
            {
                return Err(format!(
                    "商店 {id}：检查商品（1 至 5 项）、图块、价格和效果"
                ));
            }
        }
        let mut symbols = BTreeSet::new();
        for (id, a) in &self.actors {
            if a.name.trim().is_empty()
                || a.desc.trim().is_empty()
                || "@WPM".chars().nth(a.index) != Some(a.symbol)
                || !symbols.insert(a.symbol)
            {
                return Err(format!("角色 {id}：检查名称、说明与角色图集列"));
            }
        }
        if symbols.len() != 4 {
            return Err("角色表缺失 @、W、P 或 M".into());
        }
        for (id, e) in &self.equipment {
            if !matches!(id.as_str(), "sword" | "shield")
                || e.name.trim().is_empty()
                || e.desc.trim().is_empty()
                || !self.items.get(&e.item).is_some_and(|item| item.2 == *id)
            {
                return Err(format!("装备 {id}：检查名称、说明和关联道具效果"));
            }
        }
        for (id, s) in &self.statuses {
            if !matches!(id.as_str(), "poison" | "weak" | "curse")
                || s.name.trim().is_empty()
                || s.desc.trim().is_empty()
            {
                return Err(format!("状态 {id}：需要已实现的状态 ID、名称和说明"));
            }
        }
        for (id, e) in &self.events {
            if e.name.trim().is_empty()
                || e.text.trim().is_empty()
                || !matches!(e.when.as_str(), "step" | "arrive" | "battle" | "pickup")
                || !(e.effect.is_empty() && e.amount == 0 || valid_effect(&e.effect, e.amount))
                || !(e.cue.is_empty() || self.assets.get(&e.cue).is_some_and(|a| a.kind == "se"))
            {
                return Err(format!("公共事件 {id}：检查名称、内容、触发、奖励与音效"));
            }
        }
        Ok(())
    }
    fn validate_assets(&self, root: &Path) -> Result<(), String> {
        let mut columns = BTreeSet::new();
        for (id, a) in &self.assets {
            check_path(&a.path)?;
            let valid = match a.kind.as_str() {
                "cast" => a.path == "cast.png" && a.index < 30 && columns.insert(("cast", a.index)),
                "tile" => {
                    a.path == "tiles.png" && a.index < 64 && columns.insert(("tile", a.index))
                }
                "se" | "bgm" => a.path == format!("audio/{id}.wav") && a.index == 0,
                "background" => a.path == "twilight.png" && a.index == 0,
                _ => false,
            };
            if !valid
                || a.name.trim().is_empty()
                || a.source.trim().is_empty()
                || a.license.trim().is_empty()
                || !root.join(&a.path).is_file()
            {
                return Err(format!(
                    "素材 {id}：检查类型、文件 {}、图集列和来源授权备注",
                    a.path
                ));
            }
        }
        for id in [
            "bell", "deny", "door", "hit", "key", "pick", "shop", "stairs", "step", "talk", "undo",
            "win",
        ] {
            if !self.assets.get(id).is_some_and(|a| a.kind == "se") {
                return Err(format!("缺少内置音效：{id}"));
            }
        }
        if !self.music("tea")
            || !self.music("dusk")
            || !self.assets.values().any(|a| a.kind == "background")
        {
            return Err("缺少内置音乐 dusk、tea 或背景素材".into());
        }
        if columns.len() != 30 + 64 {
            return Err("素材表应包含 30 个角色列及 64 个图块列".into());
        }
        Ok(())
    }
}
fn valid_effect(effect: &str, n: i32) -> bool {
    n > 0 && crate::rules::label(effect) != "未知"
}
