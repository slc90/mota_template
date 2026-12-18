use mota_sim::{chronicle::Chronicle, devices::*, force::*, motion::*, senses::*, *};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: u32,
    title: String,
    scenes: [String; 3],
    plugins: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Map {
    pub name: String,
    pub ground: usize,
    pub hint: String,
    pub rows: Vec<String>,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Brief {
    pub name: String,
    pub hp: i32,
    pub gold: i32,
    pub capacity: i32,
    pub par: u32,
    pub intro: String,
    pub goal: String,
    pub bonus: String,
    pub win: Condition,
    pub extra: Condition,
    pub finish: String,
    pub bonus_end: String,
    pub maps: Vec<Map>,
    #[serde(default)]
    signals: Vec<Signal>,
}
pub type History = Chronicle<State, Action>;
pub struct Mission {
    pub id: String,
    pub data: Brief,
    pub engine: Engine,
    pub signature: String,
}
impl Mission {
    pub fn w(&self) -> &World {
        &self.engine.w
    }
    pub fn won(&self, s: &State) -> bool {
        self.data.win.matches(self.w(), s)
    }
    pub fn bonus(&self, s: &State) -> bool {
        self.data.extra.matches(self.w(), s)
    }
    pub fn step(&self, s: &State, a: Action) -> Result<(State, Vec<Event>), String> {
        if self.won(s) {
            return Err("已完成，不能再操作".into());
        }
        self.engine.step(s, a)
    }
    pub fn decode(&self, text: &str) -> Result<History, String> {
        History::decode(self.w().start.clone(), &self.signature, text, |s, a| {
            self.step(s, *a).map(|r| r.0)
        })
    }
    pub fn initial(&self) -> History {
        History::new(self.w().start.clone())
    }
}
pub struct Book {
    pub title: String,
    pub home: PathBuf,
    pub scenes: Vec<Mission>,
}
const RULES: [Rule; 12] = [
    MOVEMENT,
    PROPERTY,
    CARRY,
    THROW,
    BREACH,
    LOCKS,
    SCALES,
    RELAYS,
    WITNESS,
    HEARING,
    INVESTIGATE,
    CONTRACTS,
];

fn parse<T: serde::de::DeserializeOwned>(name: &str, s: &str) -> Result<T, String> {
    serde_json::from_str(s).map_err(|e| format!("{name}: {e}"))
}
fn read(p: &Path) -> Result<String, String> {
    fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))
}
impl Book {
    pub fn load() -> Result<Self, String> {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let dir = exe.parent().ok_or("缺少程序目录")?;
        let home = if dir.join("assets/night.mota").is_file() {
            dir
        } else {
            Path::new(env!("CARGO_MANIFEST_DIR"))
        }
        .to_owned();
        let root = home.join("assets");
        let raw = read(&root.join("night.mota"))?;
        let manifest: Manifest = parse("night.mota", &raw)?;
        if manifest.format != 4 {
            return Err("工程格式不符".into());
        }
        let table = read(&root.join("objects.json"))?;
        let db: BTreeMap<char, Spec> = parse("objects.json", &table)?;
        if db
            .values()
            .any(|x| x.icon >= 48 || x.open_icon.is_some_and(|i| i >= 48) || x.exit.is_some())
        {
            return Err("图块或出口定义无效".into());
        }
        let mut scenes = Vec::<Mission>::new();
        for id in manifest.scenes {
            if id.is_empty()
                || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
                || scenes.iter().any(|s| s.id == id)
            {
                return Err("场景编号不合法或重复".into());
            }
            let text = read(&root.join(format!("{id}.json")))?;
            // Stable content stamp, not an authenticity claim. Bump revision with rule semantics.
            let stamp = [&raw, &table, &text]
                .into_iter()
                .flat_map(|s| s.bytes().filter(|b| *b != b'\r'))
                .fold(0xcbf29ce484222325u64, |h, b| {
                    (h ^ b as u64).wrapping_mul(0x100000001b3)
                });
            let signature = format!("night/4.1/{id}/{stamp:016x}");
            let data: Brief = parse(&id, &text)?;
            let mut engine = Engine::new(data.build(&db).map_err(|e| format!("{id}: {e}"))?);
            for name in &manifest.plugins {
                engine.install(
                    *RULES
                        .iter()
                        .find(|r| r.name == name)
                        .ok_or_else(|| format!("未知规则 {name}"))?,
                )?;
            }
            scenes.push(Mission {
                id,
                data,
                engine,
                signature,
            });
        }
        Ok(Self {
            title: manifest.title,
            home,
            scenes,
        })
    }
}
impl Brief {
    fn build(&self, db: &BTreeMap<char, Spec>) -> Result<World, String> {
        let first = self.maps.first().ok_or("没有地图")?;
        let grid = Grid(first.rows.first().ok_or("空地图")?.len(), first.rows.len());
        if !(3..=11).contains(&grid.0)
            || !(3..=9).contains(&grid.1)
            || self.maps.len() > 8
            || !(1..=6).contains(&self.capacity)
            || !(0..=10000).contains(&self.gold)
        {
            return Err("尺寸或背包、金币超界".into());
        }
        let mut w = World {
            grid,
            walls: vec![],
            specs: vec![],
            player: usize::MAX,
            capacity: self.capacity,
            start: State {
                bodies: vec![],
                hp: self.hp,
                gold: self.gold,
                turn: 0,
                alarm: false,
                visited: 1,
            },
            signals: self.signals.clone(),
        };
        let n = self.maps.len();
        let mut links = vec![(None, None); n];
        for (f, m) in self.maps.iter().enumerate() {
            if m.rows.len() != grid.1
                || m.rows.iter().any(|r| r.len() != grid.0 || !r.is_ascii())
                || !matches!(m.ground, 0 | 2 | 4)
            {
                return Err(format!("{}：地图尺寸或材质不匹配", m.name));
            }
            for c in m.rows.iter().flat_map(|r| r.chars()) {
                let at = w.walls.len();
                w.walls.push(c == '#');
                if matches!(c, '#' | '.') {
                    continue;
                }
                let i = w.spawn(
                    db.get(&c).ok_or_else(|| format!("未知物件 {c}"))?.clone(),
                    at,
                );
                match c {
                    '@' if w.player == usize::MAX && f == 0 => w.player = i,
                    '>' if f + 1 < n && links[f].0.is_none() => links[f].0 = Some(i),
                    '<' if f > 0 && links[f].1.is_none() => links[f].1 = Some(i),
                    '@' | '>' | '<' => return Err("起点或楼梯位置非法或重复".into()),
                    _ => {}
                }
            }
        }
        for pair in links.windows(2) {
            let (Some(u), Some(d)) = (pair[0].0, pair[1].1) else {
                return Err("楼梯未配对".into());
            };
            w.specs[u].exit = w.start.bodies[d].at();
            w.specs[d].exit = w.start.bodies[u].at();
        }
        w.validate()?;
        self.win.validate(&w)?;
        self.extra.validate(&w)?;
        Ok(w)
    }
}
