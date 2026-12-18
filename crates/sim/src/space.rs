use crate::{Access, Grid};
use serde::{Deserialize, Serialize};

/// Stable index in an immutable scenario. Never recycled.
pub type Id = usize;
/// Flattened (map, y, x) with maps of equal dimensions.
pub type At = usize;
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Spec {
    pub name: String,
    pub icon: usize,
    pub open_icon: Option<usize>,
    pub mass: i32,
    pub portable: bool,
    pub solid: bool,
    pub fragile: bool,
    pub key: u8,
    pub lock: u8,
    pub price: i32,
    pub coins: i32,
    pub hearing: u8,
    pub sight: u8,
    pub patrol: bool,
    pub damage: i32,
    pub tool: bool,
    pub brittle: i32,
    pub channel: u8,
    pub pressure: i32,
    pub exit: Option<At>,
    pub tag: String,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum Place {
    Tile(At),
    Held(Id),
    Gone,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct Body {
    pub place: Place,
    pub active: bool,
    pub down: bool,
    pub claimed: bool,
    pub target: Option<(At, u8)>,
}
impl Body {
    pub fn at(&self) -> Option<At> {
        match self.place {
            Place::Tile(i) => Some(i),
            _ => None,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize)]
pub struct State {
    pub bodies: Vec<Body>,
    pub hp: i32,
    pub gold: i32,
    pub turn: u32,
    pub alarm: bool,
    pub visited: u64,
}
impl State {
    pub fn held(&self, owner: Id) -> impl Iterator<Item = Id> + '_ {
        self.bodies
            .iter()
            .enumerate()
            .filter_map(move |(i, b)| (b.place == Place::Held(owner)).then_some(i))
    }
    pub fn here(&self, at: At) -> impl Iterator<Item = Id> + '_ {
        self.bodies
            .iter()
            .enumerate()
            .filter_map(move |(i, b)| (b.place == Place::Tile(at)).then_some(i))
    }
}
#[derive(Clone)]
pub struct World {
    pub grid: Grid,
    pub walls: Vec<bool>,
    pub specs: Vec<Spec>,
    pub player: Id,
    pub capacity: i32,
    pub start: State,
    pub signals: Vec<crate::Signal>,
}
impl World {
    pub fn floor(&self, at: At) -> usize {
        at / self.grid.area()
    }
    pub fn cell(&self, at: At) -> usize {
        at % self.grid.area()
    }
    pub fn player_at(&self, s: &State) -> At {
        s.bodies[self.player].at().expect("actor on grid")
    }
    pub fn dist(&self, a: At, b: At) -> usize {
        if self.floor(a) != self.floor(b) {
            return usize::MAX;
        }
        let (x, y) = self.grid.xy(a);
        let (i, j) = self.grid.xy(b);
        x.abs_diff(i) + y.abs_diff(j)
    }
    pub fn around(&self, a: At) -> impl Iterator<Item = At> + '_ {
        let base = a - self.cell(a);
        self.grid.around(self.cell(a)).map(move |i| base + i)
    }
    pub fn load(&self, s: &State, owner: Id) -> i32 {
        s.held(owner).map(|id| self.specs[id].mass).sum()
    }
    pub fn pressure(&self, s: &State, a: At) -> i32 {
        s.here(a)
            .map(|id| self.specs[id].mass + self.load(s, id))
            .sum()
    }
    pub fn solid(&self, s: &State, id: Id) -> bool {
        let b = s.bodies[id];
        self.specs[id].solid && !b.active && !b.down
    }
    pub fn free(&self, s: &State, a: At) -> bool {
        !self.walls.get(a).copied().unwrap_or(true) && !s.here(a).any(|id| self.solid(s, id))
    }
    pub fn path(&self, s: &State, from: At, to: At) -> Option<Vec<At>> {
        if self.floor(from) != self.floor(to) || to >= self.walls.len() {
            return None;
        }
        let base = from - self.cell(from);
        let mut p = self.grid.path(self.cell(from), self.cell(to), |i| {
            if self.free(s, i + base) {
                Access::Free
            } else {
                Access::Wall
            }
        })?;
        for a in &mut p {
            *a += base
        }
        Some(p)
    }
    pub fn spawn(&mut self, spec: Spec, at: At) -> Id {
        let id = self.specs.len();
        self.specs.push(spec);
        self.start.bodies.push(Body {
            place: Place::Tile(at),
            active: false,
            down: false,
            claimed: false,
            target: None,
        });
        id
    }
}
