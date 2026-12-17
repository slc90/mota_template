use crate::data::*;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

#[derive(Clone, Serialize, Deserialize)]
pub struct Run {
    pub version: String,
    pub hero: Hero,
    pub floor: usize,
    pub pos: usize,
    pub high: usize,
    pub grids: Vec<Vec<char>>,
    pub steps: u32,
    pub fights: u32,
    pub upgrades: i32,
    pub events: VecDeque<String>,
    pub won: bool,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub seen: std::collections::BTreeSet<String>,
    #[serde(skip)]
    pub sound: String,
}

impl Run {
    pub fn new(t: &Tower) -> Self {
        let mut grids: Vec<_> = t.floors.iter().map(Floor::cells).collect();
        let pos = t.floors[0].landing();
        grids[0][pos] = '.';
        let mut r = Self {
            version: t.book.version.clone(),
            hero: t.book.start.clone(),
            floor: 0,
            pos,
            high: 0,
            grids,
            steps: 0,
            fights: 0,
            upgrades: 0,
            won: false,
            seen: Default::default(),
            sound: String::new(),
            events: VecDeque::from([t.floors[0].intro.clone()]),
        };
        t.trigger(&mut r, "enter", "arrive");
        r
    }
    pub fn grid(&self) -> &[char] {
        &self.grids[self.floor]
    }
    pub fn log(&mut self, text: impl Into<String>) {
        self.events.push_front(text.into());
        self.events.truncate(8);
    }
    pub fn jump(&mut self, t: &Tower, f: usize, down: bool) {
        let dest = &t.floors[f];
        self.floor = f;
        self.pos = if down {
            dest.find('>').unwrap()
        } else {
            dest.landing()
        };
        if f > self.high {
            self.high = f;
            self.log(dest.intro.clone());
        } else {
            self.log(format!("抵达 {:02}F · {}", f + 1, dest.name));
        }
        t.trigger(self, "enter", "arrive");
    }
    // Every non-empty tile is a destination, never a hidden cost on the way.
    pub fn routes(&self) -> [usize; CELLS] {
        let mut previous = [CELLS; CELLS];
        previous[self.pos] = self.pos;
        let mut todo = VecDeque::from([self.pos]);
        while let Some(i) = todo.pop_front() {
            for k in adjacent(i) {
                if previous[k] == CELLS && self.grid()[k] != '#' {
                    previous[k] = i;
                    if self.grid()[k] == '.' {
                        todo.push_back(k);
                    }
                }
            }
        }
        previous
    }
    pub fn route(&self, i: usize) -> Option<Vec<usize>> {
        let prev = self.routes();
        if i >= CELLS || prev[i] == CELLS {
            return None;
        }
        let mut path = vec![i];
        while path.last() != Some(&self.pos) {
            path.push(prev[*path.last().unwrap()]);
        }
        path.reverse();
        Some(path)
    }
    pub fn price(&self, offer: &Offer) -> i32 {
        offer.4
            + if matches!(offer.2.as_str(), "atk" | "def") {
                self.upgrades * 4
            } else {
                0
            }
    }
    pub fn buy(&mut self, o: &Offer) -> Result<(), String> {
        let price = self.price(o);
        if self.hero.gold < price {
            return Err(format!("还差 {} 枚金币", price - self.hero.gold));
        }
        self.hero.gold -= price;
        if matches!(o.2.as_str(), "atk" | "def") {
            self.upgrades += 1
        }
        let reward = self.hero.give(&o.2, o.3);
        self.log(format!("商猫 · {reward}   金币 −{price}"));
        Ok(())
    }
    pub fn pickup(&mut self, item: &Item) {
        let text = self.hero.give(&item.2, item.3);
        self.log(format!("获得{} · {text}", item.0));
    }
}

pub fn coord(i: usize) -> String {
    let (x, y) = xy(i);
    format!("{}{}", (b'A' + x as u8) as char, y + 1)
}
pub fn square(c: &str) -> Option<usize> {
    let x = c
        .as_bytes()
        .first()?
        .to_ascii_uppercase()
        .checked_sub(b'A')? as usize;
    let y = c.get(1..)?.parse::<usize>().ok()?.checked_sub(1)?;
    index(x, y)
}
