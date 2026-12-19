use super::*;
use std::{
    fs,
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) struct Slot {
    pub state: Option<State>,
    pub step: usize,
    pub exists: bool,
}

impl Game {
    fn slot_path(&self, n: usize) -> PathBuf {
        let name = if n == 0 {
            "auto.mtr50".into()
        } else {
            format!("slot-{n}.mtr50")
        };
        self.root.join("saves").join(name)
    }
    pub(super) fn flush(&mut self) {
        if self.dirty {
            self.dirty = false;
            self.save_delay = 1.5;
            if let Err(e) = play::write(&self.h, &self.slot_path(0), false) {
                self.message(e);
            }
        }
    }
    pub(super) fn open_slots(&mut self, save: bool) {
        self.flush();
        self.opening(if save { Panel::Save } else { Panel::Load });
        self.slots = (0..6)
            .map(|i| {
                let p = self.slot_path(i);
                let h = if p.is_file() {
                    play::read(&self.d, &p).ok()
                } else {
                    None
                };
                Slot {
                    exists: p.is_file(),
                    state: h.as_ref().map(|t| t.state().clone()),
                    step: h.map_or(0, |t| t.step()),
                }
            })
            .collect();
        if save {
            self.cursor = self.slot.max(1);
        }
    }
    pub(super) fn save_slot(&mut self) {
        let n = self.slot;
        match play::write(&self.h, &self.slot_path(n), false) {
            Ok(()) => {
                self.resume();
                self.message(format!("已保存至存档 {n}"));
            }
            Err(e) => {
                self.resume();
                self.message(e);
            }
        }
    }
    pub(super) fn slots_input(&mut self, cmd: &str) {
        let count = self.slots.len();
        if count == 0 {
            self.resume();
            return;
        }
        let n = match cmd {
            "back" | "save" | "load" => {
                self.resume();
                return;
            }
            "up" | "down" => {
                self.cursor = (self.cursor + 3) % count;
                return;
            }
            "left" | "prev" => {
                self.cursor = (self.cursor + count - 1) % count;
                return;
            }
            "right" | "next" | "tab" => {
                self.cursor = (self.cursor + 1) % count;
                return;
            }
            "ok" | "wait" => self.cursor,
            _ => match cmd.strip_prefix("slot:").unwrap_or(cmd).parse::<usize>() {
                Ok(n) if n < count => n,
                _ => return,
            },
        };
        self.cursor = n;
        self.slot = n;
        if self.panel == Panel::Save {
            if n == 0 {
                self.message("自动存档由游戏维护，请选择 1–5 号手动存档");
            } else if self.slots[n].exists {
                self.opening(Panel::Overwrite);
            } else {
                self.save_slot();
            }
        } else if self.slots[n].exists {
            self.import(&self.slot_path(n), false);
        } else {
            self.message("还没有存档");
        }
    }
    pub(super) fn import(&mut self, path: &Path, replay: bool) {
        if path.extension().and_then(|e| e.to_str()) != Some("mtr50") {
            self.message("请拖入本版的 .mtr50 录像或存档");
            return;
        }
        match play::read(&self.d, path) {
            Ok(h) => {
                if replay {
                    self.watch(h);
                } else {
                    self.preview(h);
                    self.message("读档成功");
                }
            }
            Err(e) => self.message(e),
        }
    }
    pub(super) fn open_replays(&mut self) {
        self.records = fs::read_dir(self.root.join("replays"))
            .into_iter()
            .flatten()
            .filter_map(|entry| entry.ok().map(|e| e.path()))
            .filter(|p| p.is_file() && p.extension().is_some_and(|s| s == "mtr50"))
            .collect();
        self.records.sort();
        self.opening(Panel::Records);
    }
    pub(super) fn export(&mut self, all: bool) {
        let n = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis();
        let mode = if all { "全部路线" } else { "录像" };
        let path = self.root.join("replays").join(format!("{mode}-{n}.mtr50"));
        match play::write(&self.h, &path, !all) {
            Ok(()) => self.message(format!("{mode}已导出，可在标题页的“录像回放”中打开")),
            Err(e) => self.message(e),
        }
    }
}
