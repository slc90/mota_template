use super::*;
use dialog::{DIM, WHITE, YELLOW, button};

fn strings(s: &[&str]) -> Vec<String> {
    s.iter().map(|s| s.to_string()).collect()
}

impl Game {
    pub(super) fn open_floors(&mut self, fly: bool) {
        let s = self.h.state();
        if fly && let Some(e) = movement::flight_error(s, &self.d) {
            self.message(e);
            return;
        }
        self.floors = if fly {
            // The H5 picker allows previewing a visited floor. Reachability is
            // checked separately by Action::Fly when the player confirms it.
            (0..self.d.floors.len())
                .filter(|&f| {
                    self.d.floors[f]["canFlyTo"] == true && movement::visited(s, &self.d, f)
                })
                .collect()
        } else {
            s.visited.iter().copied().collect()
        };
        if self.floors.is_empty() {
            self.message("魔杖暂时无法到达其他楼层");
            return;
        }
        let f = s.f;
        self.opening(if fly { Panel::Fly } else { Panel::Browse });
        self.cursor = self.floors.iter().position(|&n| n == f).unwrap_or(0);
    }
    fn floor_input(&mut self, cmd: &str) {
        let len = self.floors.len();
        if len == 0 {
            self.resume();
            return;
        }
        let f = self.floors[self.cursor];
        match cmd {
            "stats" | "mark" if self.panel == Panel::Browse => {
                if !self.marked.remove(&f) {
                    self.marked.insert(f);
                }
            }
            "up" => self.cursor = (self.cursor + 1).min(len - 1),
            "down" => self.cursor = self.cursor.saturating_sub(1),
            "right" | "next" => self.cursor = (self.cursor + 10).min(len - 1),
            "left" | "prev" => self.cursor = self.cursor.saturating_sub(10),
            "ok" | "wait" | "fly" if self.panel == Panel::Browse && f == self.h.state().f => {
                self.resume()
            }
            "ok" | "wait" | "fly" if cmd != "fly" || self.panel == Panel::Browse => {
                if self.perform(Action::Fly(f as u8)) {
                    self.resume();
                    self.feedback();
                }
            }
            "back" | "book" | "fly" | "browse" => self.resume(),
            _ => (),
        }
    }
    fn timeline_input(&mut self, cmd: &str) {
        let at = self.h.step();
        let b = self.h.branch();
        let branches = self.h.branches();
        match cmd {
            "back" | "time" | "replay" => self.resume(),
            "undo" | "left" => self.h.seek(at.saturating_sub(1)),
            "redo" | "right" => self.h.seek(at + 1),
            "prev" => self.h.seek(at.saturating_sub(50)),
            "next" => self.h.seek(at + 50),
            "home" => self.h.seek(0),
            "end" => self.h.seek(self.h.total()),
            "up" => self.h.switch((b + branches - 1) % branches),
            "down" => self.h.switch((b + 1) % branches),
            "rate" | "tab" => self.rate = (self.rate + 1) % RATES.len(),
            "export" => self.export(false),
            "tree" => self.export(true),
            "ok" | "wait" => {
                if at == self.h.total() {
                    self.h.seek(0);
                }
                self.flush();
                self.resume();
                self.playing = true;
                self.delay = 0.25;
            }
            _ => (),
        }
    }
    fn book_input(&mut self, cmd: &str) {
        if self.panel == Panel::Monster {
            if matches!(cmd, "ok" | "back" | "wait" | "book" | "left" | "right") {
                self.panel = Panel::Book;
            }
            return;
        }
        let n = visual::monsters(self.h.state(), &self.d).len();
        if n == 0 || matches!(cmd, "back" | "book") {
            self.resume();
            return;
        }
        match cmd {
            "prev" | "left" => self.cursor = self.cursor.saturating_sub(5),
            "next" | "right" => self.cursor = (self.cursor + 5).min(n - 1),
            "up" => self.cursor = (self.cursor + n - 1) % n,
            "down" => self.cursor = (self.cursor + 1) % n,
            "wait" | "ok" => self.panel = Panel::Monster,
            _ => {
                if let Some(i) = cmd
                    .strip_prefix("monster:")
                    .and_then(|i| i.parse::<usize>().ok())
                    .filter(|i| *i < n)
                {
                    self.cursor = i;
                    self.panel = Panel::Monster;
                }
            }
        }
    }
    fn list(&self) -> (String, Vec<String>) {
        match self.panel {
            Panel::Settings => (
                "游戏菜单".into(),
                strings(&[
                    "返回游戏",
                    "保存游戏  S",
                    "读取游戏  D",
                    "浏览地图  PgUp",
                    "录像与回退  R",
                    if self.audio {
                        "声音：开启"
                    } else {
                        "声音：关闭"
                    },
                    if self.click_direct {
                        "单击瞬移：开启"
                    } else {
                        "单击瞬移：关闭"
                    },
                    "游戏帮助",
                    "操作说明",
                    "关于游戏",
                    "返回标题",
                    "退出游戏",
                ]),
            ),
            Panel::Home => ("返回标题画面？".into(), strings(&["返回标题", "继续游戏"])),
            Panel::Restart => ("重新开始游戏？".into(), strings(&["重新开始", "继续游戏"])),
            Panel::Quit => ("退出游戏？".into(), strings(&["退出游戏", "取消"])),
            Panel::Overwrite => (
                format!("覆盖存档 {}？", self.slot),
                strings(&["覆盖存档", "取消"]),
            ),
            Panel::End => {
                let s = self.h.state();
                let title = if s.music == "GameOver" {
                    "游戏结束".into()
                } else {
                    s.end
                        .clone()
                        .filter(|s| !s.is_empty())
                        .unwrap_or_else(|| "恭喜通关".into())
                };
                (
                    title,
                    strings(&["回退一步", "读取游戏", "导出录像", "返回标题"]),
                )
            }
            _ => Default::default(),
        }
    }
    pub(super) fn panel_input(&mut self, cmd: &str) {
        let panel = self.panel;
        match panel {
            Panel::Save | Panel::Load => return self.slots_input(cmd),
            Panel::Records => {
                if cmd == "back" {
                    self.resume();
                    return;
                }
                if matches!(cmd, "prev" | "next" | "left" | "right") {
                    self.cursor = if matches!(cmd, "prev" | "left") {
                        self.cursor.saturating_sub(8)
                    } else {
                        (self.cursor + 8).min(self.records.len())
                    };
                    return;
                }
                if let Some(i) = self.turn_page(cmd, self.records.len() + 1) {
                    if let Some(path) = self.records.get(i).cloned() {
                        self.import(&path, true);
                    } else {
                        self.resume();
                    }
                }
                return;
            }
            Panel::Timeline => return self.timeline_input(cmd),
            Panel::Cursor => return self.cursor_input(cmd),
            Panel::Stats => return self.stats_input(cmd),
            Panel::Book | Panel::Monster => return self.book_input(cmd),
            Panel::Browse | Panel::Fly => return self.floor_input(cmd),
            Panel::Keyboard => {
                self.resume();
                if !matches!(cmd, "back" | "keyboard") {
                    self.input_game(cmd);
                }
                return;
            }
            Panel::AboutKeys | Panel::KeyGuide => {
                self.resume();
                return;
            }
            Panel::End if matches!(cmd, "undo" | "autoload") => {
                self.rewind(false);
                return;
            }
            Panel::End if cmd == "load" => {
                self.open_slots(false);
                return;
            }
            Panel::End if matches!(cmd, "time" | "replay") => {
                self.opening(Panel::Timeline);
                return;
            }
            _ => (),
        }
        if cmd == "back" {
            if panel == Panel::End {
                self.opening(Panel::Home);
            } else if panel == Panel::Overwrite {
                self.open_slots(true);
            } else {
                self.resume();
            }
            return;
        }
        let Some(i) = self.turn_page(cmd, self.list().1.len()) else {
            return;
        };
        match panel {
            Panel::Settings => match i {
                1 => self.open_slots(true),
                2 => self.open_slots(false),
                3 => self.open_floors(false),
                4 => self.opening(Panel::Timeline),
                5 => self.audio = !self.audio,
                6 => self.click_direct = !self.click_direct,
                7 => {
                    self.resume();
                    self.item("I300", true);
                }
                8 => self.opening(Panel::AboutKeys),
                9 => {
                    self.resume();
                    self.perform(Action::About);
                }
                10 => self.opening(Panel::Home),
                11 => self.opening(Panel::Quit),
                _ => self.resume(),
            },
            Panel::Overwrite => {
                if i == 0 {
                    self.save_slot();
                } else {
                    self.open_slots(true);
                }
            }
            Panel::End => match i {
                0 => self.rewind(false),
                1 => self.open_slots(false),
                2 => self.export(false),
                _ => self.home(),
            },
            _ if i > 0 => self.resume(),
            Panel::Home => self.home(),
            Panel::Restart => self.start(),
            Panel::Quit => {
                self.flush();
                self.quit = true;
            }
            _ => self.resume(),
        }
    }
    fn home(&mut self) {
        self.flush();
        self.title = true;
        self.opening(Panel::None);
    }
    pub(super) fn draw_panel(&self, a: &mut Art, tick: usize) {
        let s = self.h.state();
        let v = &self.v;
        let d = &self.d;
        match self.panel {
            Panel::None => (),
            Panel::Settings
            | Panel::Quit
            | Panel::Home
            | Panel::Restart
            | Panel::End
            | Panel::Overwrite => {
                let (title, entries) = self.list();
                dialog::menu(a, v, &title, &entries, self.cursor);
            }
            Panel::Book | Panel::Monster => {
                v.book(a, s, d, self.cursor, tick);
                if self.panel == Panel::Monster
                    && let Some(id) = visual::monsters(s, d).get(self.cursor)
                {
                    v.monster_detail(a, s, d, id);
                }
            }
            Panel::Fly => v.fly(a, s, d, self.floors[self.cursor], tick),
            Panel::Browse => {
                let f = self.floors[self.cursor];
                a.hits.clear();
                a.shade([113, 0, 414, 400], 0, 234);
                a.center(
                    320,
                    7,
                    19,
                    WHITE,
                    d.floors[f]["title"].as_str().unwrap_or_default(),
                );
                v.thumbnail(a, s, d, f, [160, 33, 320, 320], tick);
                button(
                    a,
                    [118, 360, 78, 30],
                    if self.marked.contains(&f) {
                        "取消标记"
                    } else {
                        "标记 B"
                    },
                    "mark",
                );
                button(a, [200, 360, 60, 30], "下层", "down");
                button(a, [264, 360, 60, 30], "上层", "up");
                button(a, [328, 360, 93, 30], "跳到本层", "ok");
                button(a, [425, 360, 75, 30], "返回", "back");
            }
            Panel::Save | Panel::Load => self.draw_slots(a, tick),
            Panel::Records => {
                let mut labels: Vec<String> = self
                    .records
                    .iter()
                    .map(|p| {
                        p.file_stem()
                            .unwrap_or_default()
                            .to_string_lossy()
                            .chars()
                            .take(22)
                            .collect()
                    })
                    .collect();
                labels.push("返回标题".into());
                let page = self.cursor / 8;
                let start = page * 8;
                let pages = labels.len().div_ceil(8);
                let title = if labels.len() == 1 {
                    "暂无录像 · 可拖入 .mtr50".into()
                } else {
                    format!("录像回放　{}/{}", page + 1, pages)
                };
                dialog::menu(
                    a,
                    v,
                    &title,
                    &labels[start..labels.len().min(start + 8)],
                    self.cursor % 8,
                );
                if start > 0 {
                    for (_, cmd) in &mut a.hits {
                        if let Some(n) = cmd
                            .strip_prefix("pick:")
                            .and_then(|e| e.parse::<usize>().ok())
                        {
                            *cmd = format!("pick:{}", start + n);
                        }
                    }
                }
                if pages > 1 {
                    button(a, [175, 358, 96, 30], "上一页", "prev");
                    button(a, [369, 358, 96, 30], "下一页", "next");
                }
            }
            Panel::Timeline => self.draw_time(a),
            Panel::Cursor => self.draw_cursor(a),
            Panel::Stats => self.draw_stats(a),
            Panel::KeyGuide => self.v.key_guide(a),
            Panel::Keyboard | Panel::AboutKeys => self.draw_keyboard(a),
        }
    }
    fn draw_slots(&self, a: &mut Art, tick: usize) {
        a.hits.clear();
        a.action([0, 0, 640, 422], "back");
        a.shade([112, 0, 416, 400], 0x000000, 231);
        a.center(
            320,
            9,
            18,
            WHITE,
            if self.panel == Panel::Save {
                "保存游戏"
            } else {
                "载入游戏"
            },
        );
        for (i, slot) in self.slots.iter().enumerate() {
            let x = 122 + (i as i32 % 3) * 134;
            let y = 38 + (i as i32 / 3) * 161;
            let name = if i == 0 {
                "自动存档".to_owned()
            } else {
                format!("存档 {i}")
            };
            let rect = [x, y, 126, 155];
            let color = if self.cursor == i || mota::paint::inside(rect, a.pointer) {
                YELLOW
            } else {
                WHITE
            };
            a.border(rect, color);
            a.center(x + 63, y + 4, 14, color, &name);
            if let Some(s) = &slot.state {
                self.v
                    .thumbnail(a, s, &self.d, s.f, [x + 15, y + 22, 96, 96], tick);
                a.center(
                    x + 63,
                    y + 120,
                    12,
                    WHITE,
                    &format!("{}F　生命 {}", s.f, s.hp),
                );
                a.center(
                    x + 63,
                    y + 136,
                    11,
                    DIM,
                    &format!("攻{} 防{}　{}步", s.atk, s.def, slot.step),
                );
            } else {
                a.center(
                    x + 63,
                    y + 72,
                    15,
                    DIM,
                    if slot.exists { "无法读取" } else { "空" },
                );
            }
            a.action(rect, format!("slot:{i}"));
        }
        button(a, [266, 363, 108, 28], "返回", "back");
    }
    fn draw_time(&self, a: &mut Art) {
        a.hits.clear();
        a.action([0, 0, 640, 422], "back");
        let h = &self.h;
        self.v.skin(a, [143, 64, 354, 280]);
        a.action([143, 64, 354, 280], "ignore");
        a.center(320, 79, 19, YELLOW, "录像与回退");
        let s = h.state();
        a.center(
            320,
            109,
            15,
            WHITE,
            &format!("第 {} 层　生命 {}　攻 {}　防 {}", s.f, s.hp, s.atk, s.def),
        );
        a.center(
            320,
            138,
            14,
            DIM,
            &format!(
                "路线 {} / {}　　　　第 {} / {} 步",
                h.branch() + 1,
                h.branches(),
                h.step(),
                h.total()
            ),
        );
        let fill = (h.step() * 301 / h.total().max(1)) as i32;
        a.rect([169, 172, 302, 5], 0x777799);
        a.rect([169, 172, fill, 5], YELLOW);
        a.rect([166 + fill, 167, 7, 15], WHITE);
        for (i, (label, cmd)) in [
            ("开头", "home"),
            ("上一步", "left"),
            ("下一步", "right"),
            ("末尾", "end"),
        ]
        .into_iter()
        .enumerate()
        {
            button(a, [164 + i as i32 * 79, 193, 75, 28], label, cmd);
        }
        for (i, (label, cmd)) in [
            ("上条路线", "up"),
            ("下条路线", "down"),
            ("播放", "ok"),
            (&format!("×{}", RATES[self.rate]), "rate"),
        ]
        .into_iter()
        .enumerate()
        {
            button(a, [164 + i as i32 * 79, 226, 75, 28], label, cmd);
        }
        button(a, [164, 259, 154, 29], "导出这条录像", "export");
        button(a, [322, 259, 154, 29], "导出全部路线", "tree");
        button(a, [230, 297, 180, 29], "从这里继续", "back");
    }
    fn draw_keyboard(&self, a: &mut Art) {
        a.hits.clear();
        a.action([0, 0, 640, 422], "back");
        if self.panel == Panel::AboutKeys {
            self.v.skin(a, [143, 62, 354, 277]);
            a.center(320, 79, 19, YELLOW, "操作说明");
            for (i, text) in [
                "方向键移动 · 点击地图自动寻路",
                "Enter 确认 · Esc / 右键返回",
                "X 手册　G 魔杖　M 留言　Z 转身",
                "S 存档　D 读档　N 重开　H 帮助",
                "A 撤销　W 重做　R 录像与路线",
                "B 统计　E 光标　PgUp / PgDn 地图",
                "拖入 .mtr50 可读取其他路线",
            ]
            .iter()
            .enumerate()
            {
                a.text(175, 115 + i as i32 * 25, 15, WHITE, text);
            }
            button(a, [264, 296, 112, 29], "返回游戏", "back");
            return;
        }
        // libs/ui.js::_drawKeyBoard: a 384×320 window and seven rows on the
        // original 32px grid, including unbound keys (which close the panel).
        self.v.skin(a, [127, 40, 384, 320]);
        a.center(319, 52, 22, YELLOW, "虚拟键盘");
        for (row, line) in [
            "F1 F2 F3 F4 F5 F6 F7 F8 F9 10 11",
            "1 2 3 4 5 6 7 8 9 0",
            "Q W E R T Y U I O P",
            "A S D F G H J K L",
            "Z X C V B N M",
            "- = [ ] \\ ; ' , . / `",
            "ES TA CA SH CT AL SP BS EN DE",
        ]
        .iter()
        .enumerate()
        {
            for (col, key) in line.split_ascii_whitespace().enumerate() {
                let rect = [
                    MAP_X + col as i32 * 32,
                    MAP_Y + (2 + row as i32) * 32,
                    32,
                    32,
                ];
                let cmd = match key {
                    "F1" => "help",
                    "H" => "keys",
                    "W" => "redo",
                    "E" => "cursor",
                    "R" => "replay",
                    "T" => "time",
                    "U" | "A" => "undo",
                    "S" => "save",
                    "D" => "load",
                    "G" => "fly",
                    "K" => "keyboard",
                    "L" | "M" => "log",
                    "Z" => "turn",
                    "X" => "book",
                    "C" | "EN" => "ok",
                    "V" => "shop",
                    "B" => "stats",
                    "N" => "restart",
                    "ES" => "settings",
                    "TA" => "tab",
                    "SP" => "wait",
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" => key,
                    _ => "dismiss",
                };
                let hot = mota::paint::inside(rect, a.pointer);
                a.center(
                    rect[0] + 16,
                    rect[1] + 7,
                    17,
                    if hot { YELLOW } else { WHITE },
                    key,
                );
                a.action(rect, cmd);
            }
        }
        button(a, [411, 313, 72, 27], "返回游戏", "back");
    }
}
