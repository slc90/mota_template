use crate::{Fact::*, Place::*, *};
impl World {
    pub fn sees(&self, s: &State, id: Id, at: At) -> bool {
        let b = s.bodies[id];
        let sight = self.specs[id].sight;
        let Some(p) = b.at() else { return false };
        if b.down || sight == 0 || self.dist(p, at) > sight as usize {
            return false;
        }
        let (x, y) = self.grid.xy(p);
        let (u, v) = self.grid.xy(at);
        if x != u && y != v {
            return false;
        }
        let d = if x == u { self.grid.0 } else { 1 };
        ((p.min(at) + 1)..p.max(at))
            .filter(|i| (i - p.min(at)) % d == 0)
            .all(|i| !self.walls[i] && !s.here(i).any(|j| j != self.player && self.solid(s, j)))
    }
    pub fn seen(&self, s: &State, a: At) -> bool {
        (0..self.specs.len()).any(|id| self.sees(s, id, a))
    }
}
pub const WITNESS: Rule = Rule {
    name: "witness",
    offer: |_, _, _| {},
    react: |t, f| match f {
        Offense(pos) => {
            for id in 0..t.w.specs.len() {
                if t.w.sees(&t.state, id, pos) {
                    t.emit(Witness(id))
                }
            }
        }
        Witness(_) if !t.state.alarm => {
            t.state.alarm = true;
            t.emit(Alarm)
        }
        _ => {}
    },
};
/// Sound uses same-floor taxicab distance; sight instead requires a clear ray.
pub const HEARING: Rule = Rule {
    name: "hearing",
    offer: |_, _, _| {},
    react: |t, f| {
        if let Noise(at, radius) = f {
            for (id, x) in t.w.specs.iter().enumerate() {
                let b = t.state.bodies[id];
                if x.hearing > 0
                    && !b.down
                    && b.at()
                        .is_some_and(|p| t.w.dist(p, at) <= x.hearing.min(radius) as usize)
                {
                    t.emit(Heard(id, at))
                }
            }
        }
    },
};
/// Deterministic, one move per world tick, including on maps left behind.
/// Investigate up to eight ticks, then return to post. Blocked agents wait.
pub const INVESTIGATE: Rule = Rule {
    name: "investigate",
    offer: |_, _, _| {},
    react: |t, f| match f {
        Heard(i, at) if t.w.specs[i].patrol => t.state.bodies[i].target = Some((at, 8)),
        Tick => {
            let w = t.w;
            for (i, x) in w.specs.iter().enumerate() {
                let b = t.state.bodies[i];
                if !x.patrol || b.down {
                    continue;
                }
                let (Some(at), Some(home)) = (b.at(), w.start.bodies[i].at()) else {
                    continue;
                };
                let dst = if let Some((a, left)) = b.target {
                    t.state.bodies[i].target = if left <= 1 { None } else { Some((a, left - 1)) };
                    a
                } else {
                    home
                };
                if at != dst
                    && let Some(path) = w.path(&t.state, at, dst)
                    && let Some(&p) = path.first()
                {
                    t.move_to(i, Tile(p))
                }
            }
        }
        _ => {}
    },
};
