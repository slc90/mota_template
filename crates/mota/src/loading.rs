//! Project entry points describe content, never executable plugin names or scripts.
use crate::{battle::Enemy, gear::Hero, grid::Grid, world::*};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path},
};
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u32,
    id: String,
    version: u32,
    #[serde(default)]
    start: Hero,
    #[serde(default)]
    title_music: Option<String>,
    #[serde(default)]
    ending_music: Option<String>,
    maps: Vec<String>,
    text: String,
    enemies: String,
    labels: String,
    help: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Book {
    title: String,
    subtitle: String,
    en: String,
    names: Vec<String>,
    goals: Vec<String>,
    scenes: BTreeMap<String, Scene>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    bgm: String,
    rows: Vec<String>,
    #[serde(default)]
    exits: BTreeMap<String, (usize, String)>,
}
struct Input<'a> {
    root: &'a Path,
    signature: u64,
}
impl Input<'_> {
    fn read<T: DeserializeOwned>(&mut self, name: &str) -> Result<T, String> {
        if Path::new(name)
            .components()
            .any(|c| !matches!(c, Component::Normal(_)))
        {
            return Err(format!("非法资源路径 {name}"));
        }
        let path = self.root.join(name);
        let data = fs::read(&path).map_err(|e| format!("{name}: {e}"))?;
        if data.len() > 2_000_000 {
            return Err(format!("{name} 超过 2 MB"));
        }
        for &b in &data {
            if b != b'\r' {
                self.signature = (self.signature ^ u64::from(b)).wrapping_mul(0x100000001b3);
            }
        }
        serde_json::from_slice(&data).map_err(|e| format!("{name}: {e}"))
    }
}
// Terrain and object vocabulary. Object zero is empty, including actor spawn.
pub(crate) const ALPHABET: &str = ".#,:^~/O_o@><NM*YVybpadsrqf12345ABCDEFGHIJKL?X+!";
impl Project {
    pub fn open(path: &Path) -> Result<Self, String> {
        let path = path
            .canonicalize()
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let root = path.parent().ok_or("缺少工程目录")?;
        let mut input = Input {
            root,
            signature: 0xcbf29ce484222325,
        };
        let m: Manifest = input.read(
            path.file_name()
                .and_then(|s| s.to_str())
                .ok_or("缺少文件名")?,
        )?;
        if m.format != 3
            || m.id.is_empty()
            || !m
                .id
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'-'))
        {
            return Err("请指定第三版工程与有效 ID".into());
        }
        let music = |id: Option<String>, fallback: &str| -> Result<String, String> {
            let id = id.unwrap_or_else(|| {
                if root.join(format!("audio/{fallback}.wav")).is_file() {
                    fallback.into()
                } else {
                    String::new()
                }
            });
            if !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
                return Err("曲名无效".into());
            }
            Ok(id)
        };
        let title_music = music(m.title_music, "a")?;
        let ending_music = music(m.ending_music, "d")?;
        let book: Book = input.read(&m.text)?;
        let enemies: Vec<Enemy> = input.read(&m.enemies)?;
        let labels = input.read(&m.labels)?;
        let help = input.read(&m.help)?;
        if m.maps.is_empty()
            || m.maps.len() > 64
            || book.names.len() != m.maps.len()
            || book.goals.len() != m.maps.len()
        {
            return Err("地图、名称与目标数量不匹配（1–64）".into());
        }
        if enemies.len() > 12
            || enemies
                .iter()
                .any(|e| e.hp < 1 || e.phases.iter().any(|p| p.hp < 1))
            || m.start.hp < 1
        {
            return Err("角色或怪物表无效".into());
        }
        for (id, s) in &book.scenes {
            if s.lines.is_empty() || s.choices.len() > 9 {
                return Err(format!("段落格式错误：{id}"));
            }
        }
        let mut maps = vec![];
        let mut links = vec![];
        for (i, file) in m.maps.iter().enumerate() {
            let data: Layout = input.read(file)?;
            let grid = Grid(data.rows.first().map_or(0, |s| s.len()), data.rows.len());
            if !(3..=26).contains(&grid.0)
                || !(3..=24).contains(&grid.1)
                || data.rows.iter().any(|s| s.len() != grid.0 || !s.is_ascii())
            {
                return Err(format!("{file}: 需要等长 ASCII 矩形，宽3–26 高3–24"));
            }
            if !data
                .bgm
                .bytes()
                .all(|c| c.is_ascii_alphanumeric() || c == b'_')
            {
                return Err(format!("{file}: 曲名无效"));
            }
            let mut initial = Room {
                objects: vec![0; grid.area()],
                ground: vec![0; grid.area()],
                visited: false,
            };
            let mut spawn = None;
            for (k, c) in data.rows.iter().flat_map(|s| s.chars()).enumerate() {
                let t = ALPHABET
                    .find(c)
                    .ok_or_else(|| format!("{file} {} 未定义图块 {c}", grid.name(k)))?
                    as u8;
                match t {
                    0..=5 | 8 | 46 => initial.ground[k] = t,
                    15 => {
                        if spawn.replace(k).is_some() {
                            return Err(format!("{file}: 重复出生点"));
                        }
                    }
                    32..=43 if (t - 32) as usize >= enemies.len() => {
                        return Err(format!("{file}: 怪物未定义"));
                    }
                    _ => initial.objects[k] = t,
                }
            }
            maps.push(Map {
                name: book.names[i].clone(),
                goal: book.goals[i].clone(),
                grid,
                bgm: data.bgm,
                start: spawn.ok_or_else(|| format!("{file}: 缺少出生点 *"))?,
                initial,
                exits: BTreeMap::new(),
            });
            links.push(data.exits);
        }
        for (f, group) in links.into_iter().enumerate() {
            for (src, (number, dst)) in group {
                let floor = number.checked_sub(1).ok_or("地图编号由1开始")?;
                let partner = maps.get(floor).ok_or("链接目标不存在")?;
                let from = maps[f].grid.at(&src).ok_or("链接起点越界")?;
                let at = if dst == "*" {
                    partner.start
                } else {
                    partner.grid.at(&dst).ok_or("落点越界")?
                };
                if !matches!(maps[f].initial.tile(from), 10..=12)
                    || !matches!(partner.initial.tile(at), 0 | 2 | 10..=12)
                {
                    return Err(format!("地图{}链接 {src} 的起点或落点不可用", f + 1));
                }
                if maps[f].exits.insert(from, Exit { floor, at }).is_some() {
                    return Err("重复出口".into());
                }
            }
            for i in 0..maps[f].grid.area() {
                if matches!(maps[f].initial.tile(i), 10..=12) && !maps[f].exits.contains_key(&i) {
                    return Err(format!("地图{} 缺少出口 {}", f + 1, maps[f].grid.name(i)));
                }
            }
        }
        Ok(Self {
            root: root.into(),
            id: m.id,
            version: m.version,
            signature: input.signature,
            title: book.title,
            title_music,
            ending_music,
            subtitle: book.subtitle,
            en: book.en,
            scenes: book.scenes,
            maps,
            enemies,
            start: m.start,
            labels,
            help,
        })
    }
}
