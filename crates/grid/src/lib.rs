//! Project-independent rectangular movement. A destination may be reachable without
//! being traversable (monsters, exits, pickups); ties follow N,W,E,S.
use std::collections::VecDeque;
#[derive(Clone, Copy, Debug)]
pub struct Grid(pub usize, pub usize);
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Access {
    Wall,
    Target,
    Free,
}
impl Grid {
    pub fn area(self) -> usize {
        self.0 * self.1
    }
    pub fn index(self, x: usize, y: usize) -> Option<usize> {
        (x < self.0 && y < self.1).then(|| x + y * self.0)
    }
    pub fn xy(self, i: usize) -> (usize, usize) {
        (i % self.0, i / self.0)
    }
    pub fn at(self, s: &str) -> Option<usize> {
        let x = s
            .as_bytes()
            .first()?
            .to_ascii_uppercase()
            .checked_sub(b'A')? as usize;
        self.index(x, s.get(1..)?.parse::<usize>().ok()?.checked_sub(1)?)
    }
    pub fn name(self, i: usize) -> String {
        let (x, y) = self.xy(i);
        format!("{}{}", (b'A' + x as u8) as char, y + 1)
    }
    pub fn neighbor(self, i: usize, dir: &str) -> Option<usize> {
        let (x, y) = self.xy(i);
        match dir {
            "up" => self.index(x, y.wrapping_sub(1)),
            "left" => self.index(x.wrapping_sub(1), y),
            "right" => self.index(x + 1, y),
            "down" => self.index(x, y + 1),
            _ => None,
        }
    }
    pub fn around(self, i: usize) -> impl Iterator<Item = usize> {
        ["up", "left", "right", "down"]
            .into_iter()
            .filter_map(move |d| self.neighbor(i, d))
    }
    pub fn routes(self, start: usize, out: &mut [usize], access: impl Fn(usize) -> Access) {
        let n = self.area();
        out.fill(n);
        out[start] = start;
        let mut queue = VecDeque::from([start]);
        while let Some(i) = queue.pop_front() {
            for k in self.around(i) {
                if out[k] == n {
                    let kind = access(k);
                    if kind != Access::Wall {
                        out[k] = i;
                        if kind == Access::Free {
                            queue.push_back(k);
                        }
                    }
                }
            }
        }
    }
    pub fn path(
        self,
        start: usize,
        target: usize,
        access: impl Fn(usize) -> Access,
    ) -> Option<Vec<usize>> {
        let mut prev = vec![0; self.area()];
        self.routes(start, &mut prev, access);
        let mut i = target;
        if *prev.get(i)? == prev.len() {
            return None;
        }
        let mut out = vec![];
        while i != start {
            out.push(i);
            i = prev[i]
        }
        out.reverse();
        Some(out)
    }
}
