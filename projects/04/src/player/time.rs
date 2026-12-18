use super::*;
use std::time::{SystemTime, UNIX_EPOCH};

impl Player {
    pub(super) fn auto(&self) -> PathBuf {
        self.dir.join(format!("{}.mtr", self.m().id))
    }
    pub(super) fn backup(&self) -> Result<(), String> {
        let path = self.auto();
        if !self.sandbox && path.is_file() {
            let old = read_record(&path)?;
            archive::write(&path.with_extension("prev.mtr"), &old)?;
        }
        Ok(())
    }
    pub(super) fn save(&self) -> Result<(), String> {
        if self.external || self.sandbox {
            return Ok(());
        }
        archive::write(&self.auto(), &self.tape.encode(&self.m().signature, false)?)
    }
    pub fn import(&mut self, path: &Path) -> Result<(), String> {
        let text = read_record(path)?;
        let (index, mut tape) = self
            .book
            .scenes
            .iter()
            .enumerate()
            .find_map(|(n, m)| m.decode(&text).ok().map(|t| (n, t)))
            .ok_or("无法回放：工程版本不符或动作记录无效")?;
        tape.seek(0);
        self.watch(index, tape, None);
        Ok(())
    }
    pub(crate) fn watch(&mut self, index: usize, tape: History, aligned: Option<[usize; 2]>) {
        self.aligned = aligned;
        self.scene = index;
        self.tape = tape;
        self.mark = None;
        self.external = true;
        self.page = Page::Time;
        self.focus();
        self.speed = 1;
        self.notice = "外部录像 · 空格播放 · 接管后才会存档".into();
        self.ttl = 3.;
        if self.aligned.is_some() {
            self.align(0)
        }
    }
    fn align(&mut self, branch: usize) {
        let Some(stops) = self.aligned else { return };
        self.tape.switch(branch);
        self.tape.seek(stops[branch]);
        self.focus();
        self.notice = format!(
            "对照 {} · 第 {} 步 · Tab 切换另一条",
            if branch == 0 { "A" } else { "B" },
            stops[branch]
        );
        self.ttl = 2.;
    }
    fn export(&mut self) -> Result<(), String> {
        if self.sandbox {
            return Err("推演不支持导出".into());
        }
        let name = format!(
            "{}-{}.mtr",
            self.m().id,
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis()
        );
        archive::write(
            &self.dir.join("replays").join(&name),
            &self.tape.encode(&self.m().signature, true)?,
        )?;
        self.notice = format!("已导出至 replays / {}", name);
        self.ttl = 4.;
        self.sfx = "ok".into();
        Ok(())
    }
    pub(super) fn time(&mut self, cmd: &str) -> Result<(), String> {
        let n = self.tape.step();
        let b = self.tape.branch();
        let count = self.tape.branches();
        match cmd {
            "back" => {
                if let Some((branch, step)) = self.mark.take() {
                    self.tape.switch(branch);
                    self.tape.seek(step);
                    self.live()
                } else {
                    self.external = false;
                    self.page = Page::Title;
                    self.focus()
                }
                return Ok(());
            }
            "take" => {
                if self.external {
                    self.backup()?
                }
                self.live();
                return self.save();
            }
            "align" | "tab" if self.aligned.is_some() => {
                self.align(1 - b);
                return Ok(());
            }
            "export" => return self.export(),
            "speed" => {
                self.speed = if self.speed == 8 { 1 } else { self.speed * 2 };
                self.delay = 0.;
                return Ok(());
            }
            "run" | "wait" | "ok" => {
                if n == self.tape.total() {
                    self.tape.seek(0);
                    self.selected = self.at()
                }
                self.playing = !self.playing && self.tape.total() > 0;
                self.delay = 0.;
                return Ok(());
            }
            "prev" | "left" => self.tape.seek(n.saturating_sub(1)),
            "next" | "right" => self.tape.seek(n + 1),
            "branch-" | "up" => self.tape.switch((b + count - 1) % count),
            "branch+" | "down" => self.tape.switch((b + 1) % count),
            _ => self.tape.seek(
                cmd.strip_prefix("seek:")
                    .and_then(|x| x.parse().ok())
                    .ok_or("请先接管再行动")?,
            ),
        }
        self.focus();
        Ok(())
    }
}
