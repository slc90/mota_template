use super::*;
impl Player {
    pub(super) fn reader(&self) -> Vec<String> {
        if self.page == Page::Book {
            return lens::manual(self.m().w(), self.s());
        }
        self.recent()
            .map(|x| x.0)
            .unwrap_or_else(|| vec!["尚未行动。".into()])
    }
    pub fn screen(&self) -> Screen {
        let m = self.m();
        let data = &m.data;
        let mut v = Screen {
            page: self.page,
            scene: self.scene,
            names: self
                .book
                .scenes
                .iter()
                .map(|m| m.data.name.clone())
                .collect(),
            can_resume: self.auto().is_file(),
            notice: self.notice.clone(),
            intro: data.intro.clone(),
            ..Default::default()
        };
        if matches!(self.page, Page::Title | Page::Help) {
            return v;
        }
        let s = self.s();
        let w = m.w();
        let map = &data.maps[w.floor(self.at())];
        lens::board(&mut v, w, s, map.ground, self.selected);
        v.title = map.name.clone();
        v.goal = if m.missed(s, false) {
            format!("已错过 · {}", data.goal)
        } else {
            data.goal.clone()
        };
        v.hint = map.hint.clone();
        v.optional = if m.missed(s, true) {
            format!("已错过 · {}", data.bonus)
        } else if m.bonus(s) {
            format!("已满足 · {}", data.bonus)
        } else {
            data.bonus.clone()
        };
        if self.page == Page::Play {
            v.actions = self.options().into_iter().map(|x| x.0).collect()
        }
        if let Some((lines, _, _)) = self.recent() {
            v.log = lines
        }
        v.detail = self
            .log
            .iter()
            .skip(10 * self.part)
            .take(10)
            .cloned()
            .collect();
        v.part = self.part + 1;
        v.parts = self.log.len().div_ceil(10).max(1);
        v.branch = 1 + self.tape.branch();
        v.branches = self.tape.branches();
        v.step = self.tape.step();
        v.total = self.tape.total();
        v.playing = self.playing;
        v.aligned = self.aligned;
        v.speed = self.speed;
        if m.won(s) {
            v.ending = data.finish.clone();
            if m.bonus(s) {
                v.ending.push_str(&data.bonus_end);
                v.medals.push("特别委托".into())
            }
            if s.turn <= data.par {
                v.medals.push("准点抵达".into())
            }
            if !s.alarm {
                v.medals.push("悄无声息".into())
            }
            if s.hp >= data.hp {
                v.medals.push("毫发无伤".into())
            }
        }
        v
    }
}
