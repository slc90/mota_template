//! One legal action set. The inspector only groups it and offers ordinary walks.
use super::*;
use Action::*;

pub(crate) fn target(s: &State, a: Action) -> Option<At> {
    match a {
        Walk(p) | Drop(_, p) | Throw(_, p) => Some(p),
        Wait => None,
        Cross(i) | Take(i) | Buy(i) | Push(i, _) | Unlock(i) | Strike(i) | Break(i) => {
            s.bodies[i].at()
        }
    }
}
fn sound(events: &[Event]) -> String {
    let mut cue = "step";
    for e in events {
        match e.fact {
            Fact::Alarm => return "alarm".into(),
            Fact::Opened(_) => cue = "gate",
            Fact::Broken(_) => cue = "break",
            Fact::Fell(_) => cue = "hit",
            Fact::Spent(_) => cue = "coin",
            Fact::Intent(Cross(_)) => cue = "gate",
            Fact::Intent(Throw(..)) => cue = "toss",
            Fact::Intent(Take(_) | Buy(_) | Drop(..) | Push(..)) => cue = "grab",
            Fact::Intent(Wait) => cue = "ok",
            _ => {}
        }
    }
    cue.into()
}
impl Player {
    pub fn actions(&self) -> Vec<Action> {
        if self.page == Page::Play {
            self.m().engine.actions(self.s())
        } else {
            vec![]
        }
    }
    pub fn recent(&self) -> Option<(Vec<String>, Vec<Event>, String)> {
        let (before, a) = self.tape.previous()?;
        let (_, events) = self.m().step(before, *a).ok()?;
        let cue = sound(&events);
        Some((lens::explain(self.m().w(), before, &events), events, cue))
    }
    fn tile(&self, cmd: &str) -> Option<At> {
        let w = self.m().w();
        let base = self.at() - w.cell(self.at());
        let cell = if let Some(n) = cmd.strip_prefix("cell:") {
            n.parse().ok()?
        } else {
            w.grid.at(cmd)?
        };
        (cell < w.grid.area()).then(|| base + cell)
    }
    fn approach(&self, p: At) -> Option<Vec<At>> {
        let w = self.m().w();
        let s = self.s();
        let a = self.at();
        if a == p || w.walls[p] {
            return None;
        }
        if w.free(s, p) {
            return w.path(s, a, p);
        }
        if w.dist(p, a) <= 1 {
            return None;
        }
        w.around(p)
            .filter_map(|q| w.path(s, a, q))
            .min_by_key(Vec::len)
    }
    pub(super) fn options(&self) -> Vec<(String, Option<Action>)> {
        let w = self.m().w();
        let s = self.s();
        let dest = self.selected;
        let mut list: Vec<_> = self
            .actions()
            .into_iter()
            .filter(|a| target(s, *a) == Some(dest))
            .map(|a| (lens::command(w, s, a), Some(a)))
            .collect();
        list.sort_by_key(|(_, a)| match a {
            Some(Throw(..)) => 4,
            Some(Drop(..)) => 3,
            Some(Walk(_)) => 2,
            Some(Strike(_) | Break(_)) => 1,
            _ => 0,
        });
        if !list.iter().any(|x| matches!(x.1, Some(Walk(_))))
            && let Some(path) = self.approach(dest)
        {
            let a = *path.last().unwrap();
            let label = if a == dest { "走到" } else { "靠近" };
            list.insert(
                0,
                (
                    format!("{label} {} · {}步", w.grid.name(w.cell(dest)), path.len()),
                    Some(Walk(a)),
                ),
            );
        }
        if list.len() <= 6 {
            return list;
        }
        let pages = list.len().div_ceil(5);
        let page = self.menu % pages;
        let mut rows: Vec<_> = list.into_iter().skip(page * 5).take(5).collect();
        rows.push((format!("更多动作  {}/{}", page + 1, pages), None));
        rows
    }
    fn move_to(&mut self, p: At) -> Result<(), String> {
        let w = self.m().w();
        self.queue = w
            .path(self.s(), self.at(), p)
            .ok_or("这里暂时走不通")?
            .into();
        self.walk()
    }
    pub(super) fn walk(&mut self) -> Result<(), String> {
        if let Some(p) = self.queue.pop_front() {
            self.act(Walk(p))?;
            self.delay = 0.10
        }
        Ok(())
    }
    pub(super) fn act(&mut self, a: Action) -> Result<(), String> {
        let (s, events) = self.m().step(self.s(), a)?;
        self.tape.try_push(a, s)?;
        self.menu = 0;
        self.selected = self.at();
        self.sfx = sound(&events);
        if self.m().won(self.s()) {
            self.live();
            self.sfx = "win".into()
        }
        Ok(())
    }
    pub(super) fn order(&mut self, cmd: &str) -> Result<(), String> {
        if let Some(n) = cmd
            .strip_prefix("do:")
            .and_then(|n| n.parse::<usize>().ok())
        {
            let &a = self.actions().get(n).ok_or("没有这项动作")?;
            return self.act(a);
        }
        if let Some(dst) = cmd.strip_prefix("go:") {
            let p = self.tile(dst).ok_or("坐标有误")?;
            return self.move_to(p);
        }
        if cmd == "wait" {
            return self.act(Wait);
        }
        let w = self.m().w();
        let a = self.at();
        if cmd == "tab" {
            let row: Vec<_> = std::iter::once(a).chain(w.around(a)).collect();
            let next = row
                .iter()
                .position(|&p| p == self.selected)
                .map_or(0, |k| (k + 1) % row.len());
            self.selected = row[next];
            self.menu = 0;
            return Ok(());
        }
        if let Some(i) = w.grid.neighbor(w.cell(a), cmd) {
            let p = a - w.cell(a) + i;
            if w.free(self.s(), p) {
                return self.act(Walk(p));
            }
            self.selected = p;
            self.menu = 0;
            return Ok(());
        }
        if let Some(p) = self.tile(cmd) {
            self.selected = p;
            self.menu = 0;
            return Ok(());
        }
        let n = if cmd == "ok" {
            1
        } else {
            cmd.parse::<usize>().map_err(|_| "请先选格，再选动作")?
        };
        let rows = self.options();
        let (_, a) = rows.get(n.wrapping_sub(1)).ok_or("请从右侧选择动作")?;
        match *a {
            None => {
                self.menu += 1;
                Ok(())
            }
            Some(Walk(p)) => self.move_to(p),
            Some(a) => self.act(a),
        }
    }
}
