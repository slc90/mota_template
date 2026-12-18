use crate::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize, Hash)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    Walk(At),
    Wait,
    Cross(Id),
    Take(Id),
    Buy(Id),
    Drop(Id, At),
    Throw(Id, At),
    Unlock(Id),
    Strike(Id),
    Break(Id),
    Push(Id, At),
}
#[derive(Clone, Copy, Debug, Serialize)]
pub enum Fact {
    Intent(Action),
    Moved(Id, Place, Place),
    Spent(i32),
    Hurt(i32),
    Opened(Id),
    Broken(Id),
    Fell(Id),
    Pressure(Id, i32),
    Pulse(u8),
    Noise(At, u8),
    Offense(At),
    Witness(Id),
    Alarm,
    Heard(Id, At),
    Tick,
}
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Event {
    pub cause: Option<usize>,
    pub fact: Fact,
}
pub struct Turn<'a> {
    pub w: &'a World,
    pub state: State,
    pub events: Vec<Event>,
    parent: Option<usize>,
}
impl Turn<'_> {
    pub fn emit(&mut self, fact: Fact) {
        self.events.push(Event {
            cause: self.parent,
            fact,
        })
    }
    pub fn move_to(&mut self, id: Id, to: Place) {
        let b = &mut self.state.bodies[id];
        let old = b.place;
        b.place = to;
        self.emit(Fact::Moved(id, old, to));
    }
    pub fn open(&mut self, id: Id) {
        self.state.bodies[id].active = true;
        self.emit(Fact::Opened(id))
    }
    pub fn hurt(&mut self, n: i32) {
        self.state.hp -= n;
        self.emit(Fact::Hurt(n))
    }
}
/// Pure, ordered extensions; no ECS, renderer or file access in a turn.
#[derive(Clone, Copy)]
pub struct Rule {
    pub name: &'static str,
    pub offer: fn(&World, &State, &mut Vec<Action>),
    pub react: fn(&mut Turn, Fact),
}
#[derive(Clone)]
pub struct Engine {
    pub w: World,
    rules: Vec<Rule>,
}
impl Engine {
    pub fn new(w: World) -> Self {
        Self { w, rules: vec![] }
    }
    pub fn install(&mut self, r: Rule) -> Result<(), String> {
        if self.rules.iter().any(|x| x.name == r.name) {
            return Err(format!("重复规则 {}", r.name));
        }
        self.rules.push(r);
        Ok(())
    }
    pub fn actions(&self, s: &State) -> Vec<Action> {
        let mut all = Vec::with_capacity(16);
        for r in &self.rules {
            (r.offer)(&self.w, s, &mut all)
        }
        all
    }
    pub fn step(&self, s: &State, a: Action) -> Result<(State, Vec<Event>), String> {
        if !self.actions(s).contains(&a) {
            return Err(format!("当前不能执行 {a:?}"));
        }
        let mut t = Turn {
            w: &self.w,
            state: s.clone(),
            events: Vec::with_capacity(8),
            parent: None,
        };
        t.state.turn = s.turn.checked_add(1).ok_or("时钟溢出")?;
        t.emit(Fact::Intent(a));
        let mut i = 0;
        for clock in [false, true] {
            if clock {
                t.parent = Some(0);
                t.emit(Fact::Tick)
            }
            while i < t.events.len() {
                if t.events.len() > 256 {
                    return Err("因果链超预算，已撤回本回合".into());
                }
                let fact = t.events[i].fact;
                t.parent = Some(i);
                for r in &self.rules {
                    (r.react)(&mut t, fact)
                }
                i += 1
            }
        }
        self.w.check(&t.state)?;
        Ok((t.state, t.events))
    }
}
