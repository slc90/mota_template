use crate::{
    controls::{Page, View},
    rules::State,
    tape::Tape,
};
impl View {
    pub fn rewind<S: State>(&mut self, t: &Tape<S>, begin: bool) {
        let leaf = t.tail(t.cursor);
        self.route = t.path(leaf);
        let leaves = t.leaves();
        self.branches = leaves.len();
        self.branch = leaves.iter().position(|&j| j == leaf).unwrap();
        self.turn = if begin {
            0
        } else {
            self.route.iter().position(|&j| j == t.cursor).unwrap()
        };
        self.total = self.route.len() - 1;
        self.return_to = self.page;
        self.page = Page::Time;
        self.playing = begin;
        self.speed = 1.;
        self.clock = 0.;
        self.confirm = false;
    }
    pub(crate) fn watch<S: State>(&mut self, cmd: &str, t: &mut Tape<S>) -> Result<(), String> {
        let confirmed = self.confirm;
        self.confirm = false;
        let running = self.playing;
        self.playing = false;
        self.clock = 0.;
        match cmd {
            "home" => self.turn = 0,
            "end" => self.turn = self.total,
            "left" => self.turn = self.turn.saturating_sub(1),
            "right" => self.turn = (self.turn + 1).min(self.total),
            "ok" | "toggle" => {
                if self.turn == self.total {
                    self.turn = 0;
                }
                self.playing = !running;
            }
            "up" | "down" => {
                self.speed = (self.speed * if cmd == "up" { 2. } else { 0.5 }).clamp(0.25, 16.);
                self.playing = running;
            }
            "tab" => {
                self.branch = (self.branch + 1) % self.branches;
                self.route = t.path(t.leaves()[self.branch]);
                self.total = self.route.len() - 1;
                self.turn = self.turn.min(self.total);
            }
            "back" | "time" => {
                self.page = self.return_to;
                self.external = false;
            }
            "fork" => {
                if self.external && !confirmed {
                    self.notice = "再按一次接管，自动进度将切换至此录像".into();
                    self.confirm = true;
                } else {
                    t.cursor = self.route[self.turn];
                    self.context(&t.now().run);
                    self.dirty = true;
                    self.external = false;
                    self.notice = "已接管 · 原路线保留在时间机器中".into();
                }
            }
            _ => {
                if let Some(n) = cmd
                    .strip_prefix("seek:")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    self.turn = n.min(self.total)
                } else {
                    return Err("回放中：ok 播停，tab 换线，fork 接管，back 返回".into());
                }
            }
        }
        Ok(())
    }
}
