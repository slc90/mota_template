//! Immutable H5 definitions and copy-on-write room snapshots for `Chronicle`.
use crate::{events::Script, expr};
use serde::Deserialize;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    ops::{Deref, DerefMut},
    path::Path,
    sync::Arc,
};

pub const SOURCE: &str = "8584c2a75666c5aa104b7ab91cad0c84dc994b82ce6e867dd38fcd68a3151399";
pub const SIDE: usize = 13;
const AREA: usize = SIDE * SIDE;

pub fn delta(dir: &str) -> (i32, i32) {
    match dir {
        "left" => (-1, 0),
        "up" => (0, -1),
        "right" => (1, 0),
        "down" => (0, 1),
        _ => (0, 0),
    }
}

pub fn inside(x: i32, y: i32) -> bool {
    (1..=11).contains(&x) && (1..=11).contains(&y)
}

fn index(x: i32, y: i32) -> Option<usize> {
    if (x as usize) < SIDE && (y as usize) < SIDE {
        Some(y as usize * SIDE + x as usize)
    } else {
        None
    }
}

#[derive(Deserialize)]
pub struct Data {
    source: String,
    pub floors: Vec<Value>,
    pub maps: Value,
    pub items: Value,
    pub enemies: Value,
    pub icons: Value,
    pub common: Value,
    pub meta: Value,
    #[serde(skip)]
    tiles: Vec<(String, String)>,
    #[serde(skip)]
    numbers: BTreeMap<String, u16>,
    #[serde(skip)]
    rooms: Vec<Arc<Room>>,
}

impl Data {
    pub fn load(root: &Path) -> Result<Self, String> {
        let path = root.join("tower.json");
        let bytes = fs::read(&path).map_err(|e| {
            format!(
                "无法读取 {}：{e}。请先运行 projects/50/tools/import51.py 导入 51.zip。",
                path.display()
            )
        })?;
        let mut data: Self =
            serde_json::from_slice(&bytes).map_err(|e| format!("楼层数据损坏：{e}"))?;
        if data.source != SOURCE
            || data.floors.len() != 51
            || data.meta["firstData"]["floorId"] != "MT1"
        {
            return Err("本项目需要 51.zip 中的《50层魔塔》Ver 3.0 数据".into());
        }
        // H5 supplies this special impassable but transparent tile in the engine.
        data.maps["17"] = serde_json::json!({"id":"airwall", "cls":"terrains", "noPass":true});
        for (key, def) in data.maps.as_object().ok_or("缺少图块表")? {
            let n: u16 = key.parse().map_err(|_| format!("图块编号异常：{key}"))?;
            let id = def["id"].as_str().ok_or("缺少图块名称")?;
            let cls = def["cls"].as_str().ok_or("缺少图块类型")?;
            if data.tiles.len() <= n as usize {
                data.tiles.resize_with(n as usize + 1, Default::default);
            }
            data.tiles[n as usize] = (id.into(), cls.into());
            data.numbers.insert(id.into(), n);
        }
        for (f, floor) in data.floors.iter().enumerate() {
            let room = Room::read(floor, f, &data).map_err(|e| format!("MT{f}: {e}"))?;
            data.rooms.push(Arc::new(room));
        }
        Ok(data)
    }

    pub fn id(&self, n: u16) -> &str {
        self.tiles
            .get(n as usize)
            .map_or("", |pair| pair.0.as_str())
    }
    pub fn class(&self, n: u16) -> &str {
        self.tiles
            .get(n as usize)
            .map_or("", |pair| pair.1.as_str())
    }
    pub fn num(&self, id: &str) -> u16 {
        self.numbers.get(id).copied().unwrap_or(0)
    }
    pub fn ratio(&self, f: usize) -> i64 {
        self.floors[f]["ratio"].as_i64().unwrap_or(1)
    }
    pub fn audio<'a>(&'a self, name: &'a str) -> &'a str {
        let audio = self.meta["main"]["nameMap"][name].as_str().unwrap_or(name);
        audio.strip_suffix(".mp3").unwrap_or(audio)
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Room {
    map: [u16; AREA],
    bg: [u16; AREA],
    fg: [u16; AREA],
    hidden: [bool; AREA],
    detached: [bool; AREA],
}

impl Room {
    fn read(floor: &Value, f: usize, data: &Data) -> Result<Self, String> {
        if floor["floorId"] != format!("MT{f}") || floor["width"] != SIDE || floor["height"] != SIDE
        {
            return Err("地图编号或尺寸不符".into());
        }
        let layer = |name: &str| -> Result<[u16; AREA], String> {
            let rows = floor[name]
                .as_array()
                .ok_or_else(|| format!("缺少 {name}"))?;
            let mut tiles = [0; AREA];
            if rows.is_empty() && name != "map" {
                return Ok(tiles);
            }
            if rows.len() != SIDE
                || rows
                    .iter()
                    .any(|row| row.as_array().map(Vec::len) != Some(SIDE))
            {
                return Err(format!("{name} 应是 13 × 13"));
            }
            for (i, n) in tiles.iter_mut().enumerate() {
                *n = rows[i / SIDE][i % SIDE]
                    .as_u64()
                    .and_then(|x| x.try_into().ok())
                    .ok_or("图块格式错误")?;
                if *n != 0 && data.id(*n).is_empty() {
                    return Err(format!("未知图块 {n}"));
                }
            }
            Ok(tiles)
        };
        let mut hidden = [false; AREA];
        for (pos, v) in floor["events"].as_object().ok_or("缺少事件表")? {
            let (x, y) = pos.split_once(',').ok_or("事件坐标格式错误")?;
            let k = index(
                x.parse().map_err(|_| "事件横坐标异常")?,
                y.parse().map_err(|_| "事件纵坐标异常")?,
            )
            .ok_or("事件坐标越界")?;
            hidden[k] = v["enable"] == false;
        }
        Ok(Self {
            map: layer("map")?,
            bg: layer("bgmap")?,
            fg: layer("fgmap")?,
            hidden,
            detached: [false; AREA],
        })
    }
}

// Walking steps dominate replay trees. Share even large dialogue flags and
// overridden enemy tables until a script actually changes them.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Variables(Arc<BTreeMap<String, Value>>);

impl Deref for Variables {
    type Target = BTreeMap<String, Value>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl DerefMut for Variables {
    fn deref_mut(&mut self) -> &mut Self::Target {
        Arc::make_mut(&mut self.0)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Prompt {
    pub text: String,
    pub choices: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct State {
    pub f: usize,
    pub x: i32,
    pub y: i32,
    pub dir: String,
    pub hp: i64,
    pub atk: i64,
    pub def: i64,
    pub money: i64,
    pub items: BTreeMap<String, i64>,
    pub flags: Variables,
    pub enemies: Variables,
    pub visited: BTreeSet<usize>,
    pub music: String,
    pub cue: String,
    pub tip: String,
    pub end: Option<String>,
    pub prompt: Option<Prompt>,
    pub script: Script,
    rooms: Arc<Vec<Arc<Room>>>,
}

impl State {
    pub fn new(d: &Data) -> Self {
        let h = &d.meta["firstData"]["hero"];
        let pos = &h["loc"];
        let mut flags = Variables::default();
        if let Some(values) = h["flags"].as_object() {
            for (k, v) in values {
                flags.insert(k.clone(), v.clone());
            }
        }
        let mut items = BTreeMap::new();
        for kind in ["constants", "tools", "equips"] {
            if let Some(table) = h["items"][kind].as_object() {
                for (k, v) in table {
                    items.insert(k.clone(), v.as_i64().unwrap_or_default());
                }
            }
        }
        Self {
            f: 1,
            x: pos["x"].as_i64().unwrap_or(6) as i32,
            y: pos["y"].as_i64().unwrap_or(11) as i32,
            dir: pos["direction"].as_str().unwrap_or("down").into(),
            hp: h["hp"].as_i64().unwrap_or(1000),
            atk: h["atk"].as_i64().unwrap_or(100),
            def: h["def"].as_i64().unwrap_or(100),
            money: h["money"].as_i64().unwrap_or_default(),
            items,
            flags,
            enemies: Variables::default(),
            visited: BTreeSet::from([1]),
            music: d
                .audio(d.floors[1]["bgm"].as_str().unwrap_or_default())
                .to_owned(),
            cue: String::new(),
            tip: String::new(),
            end: None,
            prompt: None,
            script: Script::default(),
            rooms: Arc::new(d.rooms.clone()),
        }
    }
    pub fn pos(&self) -> (i32, i32) {
        (self.x, self.y)
    }
    pub fn item(&self, id: &str) -> i64 {
        self.items.get(id).copied().unwrap_or(0)
    }
    pub fn give(&mut self, id: &str, amount: i64) {
        let new = self.item(id).saturating_add(amount);
        if new > 0 {
            self.items.insert(id.to_owned(), new);
        } else {
            self.items.remove(id);
        }
    }
    pub fn flag(&self, key: &str) -> &Value {
        self.flags.get(key).unwrap_or(&Value::Null)
    }
    pub fn has(&self, key: &str) -> bool {
        expr::truth(self.flag(key))
    }
    pub fn set_flag(&mut self, key: &str, value: impl Into<Value>) {
        let v = value.into();
        if &v == self.flag(key) {
            return;
        }
        if v.is_null() {
            self.flags.remove(key);
        } else {
            self.flags.insert(key.into(), v);
        }
    }
    pub fn enemy<'a>(&'a self, d: &'a Data, id: &str) -> &'a Value {
        self.enemies.get(id).unwrap_or_else(|| &d.enemies[id])
    }
    fn cell(&self, f: usize, x: i32, y: i32) -> Option<(&Room, usize)> {
        Some((self.rooms.get(f)?, index(x, y)?))
    }
    fn cell_mut(&mut self, f: usize, x: i32, y: i32) -> Option<(&mut Room, usize)> {
        let k = index(x, y)?;
        let room = Arc::make_mut(&mut self.rooms).get_mut(f)?;
        Some((Arc::make_mut(room), k))
    }
    pub fn tile(&self, f: usize, x: i32, y: i32) -> u16 {
        self.cell(f, x, y)
            .map_or(0, |(r, k)| if r.hidden[k] { 0 } else { r.map[k] })
    }
    pub fn raw_tile(&self, f: usize, x: i32, y: i32) -> u16 {
        self.cell(f, x, y).map_or(0, |(r, k)| r.map[k])
    }
    pub fn set_tile(&mut self, f: usize, x: i32, y: i32, n: u16) {
        if let Some((r, k)) = self.cell_mut(f, x, y) {
            r.map[k] = n;
            r.hidden[k] = false;
        }
    }
    pub fn bg(&self, f: usize, x: i32, y: i32) -> u16 {
        self.cell(f, x, y).map_or(0, |(r, k)| r.bg[k])
    }
    pub fn fg(&self, f: usize, x: i32, y: i32) -> u16 {
        self.cell(f, x, y).map_or(0, |(r, k)| r.fg[k])
    }
    pub fn set_bg(&mut self, f: usize, x: i32, y: i32, n: u16) {
        if let Some((r, k)) = self.cell_mut(f, x, y) {
            r.bg[k] = n;
        }
    }
    pub fn set_fg(&mut self, f: usize, x: i32, y: i32, n: u16) {
        if let Some((r, k)) = self.cell_mut(f, x, y) {
            r.fg[k] = n;
        }
    }
    pub fn disable(&mut self, f: usize, x: i32, y: i32, disabled: bool) {
        if let Some((r, k)) = self.cell_mut(f, x, y) {
            r.hidden[k] = disabled;
        }
    }
    pub fn disabled(&self, f: usize, x: i32, y: i32) -> bool {
        self.cell(f, x, y).is_some_and(|(r, k)| r.hidden[k])
    }
    pub fn detach(&mut self, f: usize, x: i32, y: i32) {
        if let Some((r, k)) = self.cell_mut(f, x, y) {
            r.detached[k] = true;
        }
    }
    pub fn detached(&self, f: usize, x: i32, y: i32) -> bool {
        self.cell(f, x, y).is_some_and(|(r, k)| r.detached[k])
    }
}
