use crate::{
    game::{Game, Page::*},
    history::{Frame, Playback, SPEED, Tape},
};
use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};
impl Game {
    pub fn timeline_path(&self, manual: bool) -> PathBuf {
        self.saves.0.join(if manual {
            "bookmark.mtr"
        } else {
            "continue.mtr"
        })
    }
    pub fn restore_line(&mut self, slot: Option<bool>) {
        if !self.tower.hooks.history {
            return;
        }
        let saved = slot.and_then(|m| Tape::read(&self.timeline_path(m), &self.tower).ok());
        if let Some(tape) = saved {
            let f = tape.frame(tape.head);
            if serde_json::to_vec(&f.run).ok() == serde_json::to_vec(&self.run).ok() {
                f.apply(self);
                self.time.tape = tape;
                return;
            }
        }
        self.time.tape = Tape::new(&self.tower, self.agent, Frame::capture(self));
    }
    pub fn archive(&self, manual: bool) -> Result<(), String> {
        if self.tower.hooks.history && !self.time.tape.nodes.is_empty() {
            self.time.tape.write(&self.timeline_path(manual))?;
        }
        Ok(())
    }
    pub fn walk_history(&mut self, redo: bool) -> Result<(), String> {
        let tape = &mut self.time.tape;
        let id = if redo {
            let path = tape.path(tape.tip);
            let pos = path
                .iter()
                .position(|&id| id == tape.head)
                .ok_or("没有选择分支")?;
            *path.get(pos + 1).ok_or("已经抵达分支末端")?
        } else {
            if tape.head == 0 {
                return Err("已到本次旅程起点".into());
            }
            tape.nodes[tape.head].parent
        };
        tape.head = id;
        tape.frame(id).apply(self);
        self.cue = "undo";
        self.notice = if redo {
            "已重做"
        } else {
            "已撤回 · Y 重做"
        }
        .into();
        self.autosave();
        Ok(())
    }
    fn shelf(&self) -> PathBuf {
        Path::new("replays").join(&self.tower.campaign)
    }
    pub fn library(&mut self) {
        let mut files = vec![];
        for dir in [
            self.shelf(),
            self.asset_root().join("replays").join(&self.tower.campaign),
        ] {
            if let Ok(rows) = fs::read_dir(dir) {
                files.extend(
                    rows.flatten()
                        .map(|e| e.path())
                        .filter(|p| p.extension().is_some_and(|s| s == "mtr") && p.is_file()),
                );
            }
        }
        files.sort_by(|a, b| b.file_name().cmp(&a.file_name()));
        if self.timeline_path(false).exists() {
            files.insert(0, self.timeline_path(false));
        }
        self.time.library = files;
        self.open(Replays);
    }
    pub fn export_movie(&mut self) -> Result<(), String> {
        let id = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let name = format!("{}-{id}.mtr", if self.agent { "Lumi" } else { "Player" });
        let file = self.shelf().join(&name);
        // Export the branch on screen without changing the live undo/redo cursor.
        let tape = &mut self.time.tape;
        let (head, tip) = (tape.head, tape.tip);
        if let Some(p) = &self.time.player {
            tape.head = p.route[p.pos];
            tape.tip = *p.route.last().unwrap();
        }
        let result = tape.write(&file);
        (tape.head, tape.tip) = (head, tip);
        result?;
        self.notice = format!("已导出 · {}", file.display());
        Ok(())
    }
    pub fn movie(&mut self, file: Option<&Path>) -> Result<(), String> {
        if !self.tower.hooks.history {
            return Err("当前工程未启用时间机器".into());
        }
        self.flush(); // A later seek inside this same batch must never be saved.
        if let Some(path) = file {
            self.time.tape = Tape::read(path, &self.tower)?;
        }
        let line = &self.time.tape;
        if line.nodes.is_empty() {
            return Err("还没有旅程记录".into());
        }
        let route = line.path(line.tip);
        let pos = if file.is_some() {
            0
        } else {
            route.iter().position(|&i| i == line.head).unwrap_or(0)
        };
        self.time.player = Some(Playback {
            live: Frame::capture(self),
            route,
            branches: line.leaves(),
            pos,
            playing: file.is_some(),
            speed: 2,
            elapsed: 0.,
            trail: vec![],
            crossed: 0,
            imported: file.is_some(),
            confirm: false,
        });
        self.seek(pos, false);
        if file.is_some() {
            let p = self.time.player.as_mut().unwrap();
            p.playing = p.route.len() > 1;
        }
        Ok(())
    }
    fn seek(&mut self, pos: usize, sound: bool) {
        let p = self.time.player.as_mut().unwrap();
        p.pos = pos.min(p.route.len() - 1);
        let id = p.route[p.pos];
        p.confirm = false;
        if p.pos == p.route.len() - 1 || !sound {
            p.playing = false;
        }
        if !sound {
            p.elapsed = 0.;
        }
        self.cue = "";
        self.extra_cue.clear();
        if sound {
            let cue = self.time.tape.nodes[id].cue.as_str();
            if let Some(k) = [
                "step", "hit", "talk", "pick", "stairs", "key", "bell", "win", "door", "shop",
                "undo", "deny",
            ]
            .iter()
            .copied()
            .find(|k| *k == cue)
            {
                self.cue = k;
            } else {
                self.extra_cue = cue.to_string();
            }
        }
        self.time.tape.frame(id).apply(self);
        // Reconstruct only the *visual* route. Never simulate a caption from a file.
        let p = self.time.player.as_mut().unwrap();
        p.crossed = 0;
        p.trail.clear();
        if self.page == Play
            && let Some(&next) = p.route.get(p.pos + 1)
        {
            let n = &self.time.tape.nodes[next];
            if let Some(i) = crate::run::square(&n.command)
                && let Some(mut path) = self.run.route(i)
            {
                let distance = n.frame.run.steps.saturating_sub(self.run.steps) as usize;
                let stop = matches!(n.frame.page, Shop | Talk) as usize;
                if distance > 1 && distance + 1 + stop == path.len() {
                    path.truncate(distance);
                    p.trail = path;
                }
            }
        }
        self.revision += 1;
    }
    /// During an automatic replay the actor traverses intermediate tiles without
    /// changing the authoritative position, rewards, or the selected fork point.
    pub fn visual_position(&self) -> usize {
        self.time
            .player
            .as_ref()
            .and_then(|p| p.trail.get(p.crossed))
            .copied()
            .unwrap_or(self.run.pos)
    }
    pub fn tick_movie(&mut self, delta: f32) {
        if let Some(p) = self.time.player.as_mut() {
            p.elapsed += delta * SPEED[p.speed];
        }
        loop {
            let Some(p) = self.time.player.as_mut() else {
                return;
            };
            if !p.playing {
                return;
            }
            let node = &self.time.tape.nodes[p.route[p.pos]];
            let duration = match node.frame.page {
                Talk => 2.4,
                Shop => 1.25,
                _ => match node.cue.as_str() {
                    "step" => 0.24,
                    "hit" | "stairs" => 0.95,
                    _ => 0.66,
                },
            };
            let walk = 0.095;
            let crossed = ((p.elapsed - duration).max(0.) / walk) as usize;
            let crossed = crossed.min(p.trail.len().saturating_sub(1));
            if p.crossed != crossed {
                p.crossed = crossed;
                self.revision += 1;
                self.cue = "";
                self.extra_cue.clear();
            }
            let duration = duration + p.trail.len() as f32 * walk;
            if p.elapsed < duration {
                return;
            }
            p.elapsed -= duration;
            let next = p.pos + 1;
            self.seek(next, true);
        }
    }
    pub fn player_action(&mut self, a: &str) -> Result<(), String> {
        let p = self.time.player.as_mut().unwrap();
        let pos = p.pos;
        let last = p.route.len() - 1;
        if p.confirm && !matches!(a, "ok" | "fork") {
            p.confirm = false;
            return Ok(());
        }
        match a {
            "back" | "time" => {
                let p = self.time.player.take().unwrap();
                p.live.apply(self);
                if p.imported {
                    self.time.tape = Tape::default();
                }
            }
            "fork" | "ok" => {
                if p.imported && !p.confirm {
                    p.playing = false;
                    p.confirm = true;
                    return Ok(());
                }
                let p = self.time.player.take().unwrap();
                self.time.tape.tip = *p.route.last().unwrap();
                self.time.tape.head = p.route[pos];
                self.notice = "已接管 · 继续行动会保留原来的分支".into();
                self.autosave();
            }
            "toggle" => {
                let play = !p.playing;
                if pos == last {
                    self.seek(0, false);
                }
                let p = self.time.player.as_mut().unwrap();
                p.playing = play && last > 0;
                p.elapsed = 0.;
                p.crossed = 0;
            }
            "left" | "undo" => self.seek(pos.saturating_sub(1), false),
            "right" | "redo" => self.seek(pos + 1, false),
            "home" => self.seek(0, false),
            "end" => self.seek(last, false),
            "up" => p.speed = (p.speed + 1).min(SPEED.len() - 1),
            "down" => p.speed = p.speed.saturating_sub(1),
            "tab" | "branch" => {
                let old = p
                    .branches
                    .iter()
                    .position(|v| Some(v) == p.route.last())
                    .unwrap_or(0);
                let tip = p.branches[(old + 1) % p.branches.len()];
                let next = self.time.tape.path(tip);
                let common = next
                    .iter()
                    .zip(&p.route)
                    .take_while(|(a, b)| a == b)
                    .count();
                p.route = next;
                self.seek(pos.min(common.saturating_sub(1)), false);
            }
            "record" => self.export_movie()?,
            _ if a.starts_with("seek:") => {
                self.seek(a[5..].parse().map_err(|_| "需要节点序号")?, false)
            }
            _ => return Err("正在查看时间线 · Esc 返回，Enter 接管".into()),
        }
        Ok(())
    }
}
