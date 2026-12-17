//! Project inspector. The play state is never used as the editable map.
use crate::{
    art::*,
    board::info,
    data::{CELLS, N},
    game::Game,
    run::{coord, square},
};
mod catalog;
mod maps;
use Tab::*;
use catalog::{entries, locations};
use maps::{events, theme};

#[derive(Default, Clone, Copy, PartialEq, Eq)]
enum Tab {
    #[default]
    Map,
    Actor,
    Monster,
    Item,
    Gear,
    Status,
    Shop,
    Event,
    Atlas,
    Audio,
}
const TABS: [(Tab, &str); 10] = [
    (Map, "地图"),
    (Actor, "角色"),
    (Monster, "怪物"),
    (Item, "道具"),
    (Gear, "装备"),
    (Status, "状态"),
    (Shop, "商店"),
    (Event, "事件"),
    (Atlas, "图集"),
    (Audio, "声音"),
];
const PAGE: usize = 13;
const ROWS: usize = 7;
const STRIPE: u32 = 0x20243d;
#[derive(Default)]
pub struct Browser {
    pub preview: String,
    tab: Tab,
    selected: [usize; TABS.len()],
    event_page: usize,
    refs: usize,
    detail: usize,
    notes: usize,
    towers: Option<usize>,
}
impl Browser {
    fn select(&mut self, tab: Tab, n: usize) {
        self.tab = tab;
        self.selected[tab as usize] = n;
        self.detail = 0;
        self.refs = 0;
    }
    fn index(&self) -> usize {
        self.selected[self.tab as usize]
    }
}
fn focus(g: &mut Game, f: usize, i: usize) {
    g.view_floor = f;
    g.focus = i;
    g.browser.select(Map, 0);
    g.browser.notes = 0;
    g.browser.event_page = events(g).iter().position(|e| e.0 == i).unwrap_or(0) / ROWS;
}
fn step(i: usize, len: usize, prev: bool) -> usize {
    if prev {
        (i + len - 1) % len
    } else {
        (i + 1) % len
    }
}
fn preview(g: &mut Game, id: &str) -> Result<(), String> {
    if g.browser.preview == id {
        g.browser.preview.clear();
        return Ok(());
    }
    if !g.audio_enabled || g.muted {
        return Err("当前已静音，无法预听".into());
    }
    g.browser.preview = id.to_owned();
    Ok(())
}
fn jump(g: &mut Game, n: usize) -> Result<(), String> {
    let list = entries(g, g.browser.tab);
    let selected = list.get(g.browser.index()).ok_or("没有选中条目")?;
    let refs = locations(g, selected);
    let &(f, i, _) = refs.get(n).ok_or("本塔没有对应位置")?;
    focus(g, f, i);
    Ok(())
}
pub fn control(g: &mut Game, action: &str) -> Result<(), String> {
    let (key, tail) = action.split_once(':').unwrap_or((action, ""));
    let num = || tail.parse::<usize>().map_err(|_| "无效索引");
    let tab = g.browser.tab;
    let f = g.view_floor;
    let room = &g.tower.floors[f];
    if g.browser.towers.is_some() {
        match key {
            "towers" => g.browser.towers = Some(num()?),
            "back" => g.browser.towers = None,
            _ => {}
        }
        return Ok(());
    }
    match key {
        "back" if tab != Map => g.browser.select(Map, 0),
        "back" if g.studio => g.browser.preview.clear(),
        "back" | "leave" if !g.studio => {
            g.browser.preview.clear();
            g.open(g.return_to)
        }
        "towers" if g.studio => g.browser.towers = Some(0),
        "reload" => g.reload_project()?,
        "stop" => g.browser.preview.clear(),
        "tab" => {
            let i = if tail.is_empty() {
                (tab as usize + 1) % TABS.len()
            } else {
                num()?
            };
            let &(new, _) = TABS.get(i).ok_or("未知类别")?;
            g.browser.select(new, g.browser.selected[i]);
        }
        "detail" => g.browser.detail = num()?,
        "notes" => g.browser.notes = num()?,
        "events" => g.browser.event_page = num()?,
        "refs" => g.browser.refs = num()?,
        "find" => {
            let (kind, id) = tail.split_once(':').ok_or("未指定条目")?;
            let &(target, _) = TABS
                .get(kind.parse::<usize>().map_err(|_| "未知类别")?)
                .ok_or("未知类别")?;
            let n = entries(g, target)
                .iter()
                .position(|row| row.id == id)
                .ok_or("数据库没有这个条目")?;
            g.browser.select(target, n);
        }
        "row" if tab != Map => {
            let i = num()?;
            if i < entries(g, tab).len() {
                g.browser.select(tab, i)
            }
        }
        "jump" => jump(g, num()?)?,
        "up" | "down" | "left" | "right" if tab != Map => {
            let count = entries(g, tab).len().max(1);
            let i = g.browser.index();
            let n = if matches!(key, "left" | "right") {
                step(i / PAGE, count.div_ceil(PAGE), key == "left") * PAGE
            } else {
                step(i, count, key == "up")
            };
            g.browser.select(tab, n);
        }
        "ok" if tab == Audio => {
            let rows = entries(g, Audio);
            let row = rows.get(g.browser.index()).ok_or("没有选中音频")?;
            let id = row.id.clone();
            if row.kind == "se" {
                catalog::cue(g, &id)?
            } else {
                preview(g, &id)?
            }
        }
        "ok" if tab != Map => jump(g, g.browser.refs.saturating_mul(PAGE))?,
        "ok" | "listen" => {
            let id = theme(g, f).to_owned();
            preview(g, &id)?
        }
        "floor" | "left" | "prev" | "right" | "next" => {
            let n = if key == "floor" {
                num()?
            } else {
                step(f, g.tower.floors.len(), matches!(key, "left" | "prev"))
            };
            let dest = g.tower.floors.get(n).ok_or("未知楼层")?;
            focus(g, n, dest.find('@').or_else(|| dest.find('<')).unwrap_or(0));
        }
        "up" | "down" => {
            // Entry triggers have no square; opening one with an arrow would
            // strand keyboard navigation in the database at each wrap.
            let mut rows = events(g);
            rows.retain(|&(i, _)| i < CELLS);
            if !rows.is_empty() {
                let prev = key == "up";
                let n = rows
                    .iter()
                    .position(|e| e.0 == g.focus)
                    .map_or(if prev { rows.len() - 1 } else { 0 }, |i| {
                        step(i, rows.len(), prev)
                    });
                focus(g, f, rows[n].0)
            }
        }
        "enter" => {
            let id = room.events.get("enter").ok_or("本层没有入层事件")?;
            let cmd = format!("find:{}:{id}", Event as usize);
            control(g, &cmd)?;
        }
        "copy" | "paste" | "clear" | "export" | "undo" if tab == Map => {
            if matches!(key, "paste" | "clear") && room.events.contains_key(&coord(g.focus)) {
                return Err("此格已绑定公共事件，请在楼层文件中修改".into());
            }
            g.notice = g.draft.edit(&g.tower, f, g.focus, key)?;
            g.browser.detail = 0;
        }
        _ if tab == Map => focus(g, f, square(action).ok_or("请选择地图格子")?),
        _ => return Err("请在地图页面操作".into()),
    }
    Ok(())
}

impl Art {
    fn directory_title(&mut self, title: &str, count: &str) {
        self.band(32, 96, title);
        self.rect([188, 94, 61, 22], PANEL);
        self.right(245, 97, 14, FAINT, count);
    }
    fn line_fit(&mut self, x: i32, y: i32, w: i32, size: i32, c: u32, s: &str) {
        let mut text = String::new();
        let mut used = 0;
        for ch in s.chars() {
            used += self.width(&ch.to_string(), size, 1);
            if used > w || ch == '\n' {
                while !text.is_empty() && self.width(&text, size, 1) > w - size {
                    text.pop();
                }
                text.push('…');
                break;
            }
            text.push(ch);
        }
        self.bold(x, y, size, c, &text);
    }
    fn browse_row(&mut self, b: Box4, cmd: String, selected: bool) -> u32 {
        let [x, y, _w, h] = b;
        if selected {
            self.rect(b, 0x393143);
            self.rect([x, y, 3, h], GOLD);
        }
        if inside(b, self.pointer) {
            self.shade(b, BLUE, 28);
            self.border(b, BLUE)
        }
        self.action(b, cmd);
        if selected {
            GOLD
        } else if inside(b, self.pointer) {
            BLUE
        } else {
            PAPER
        }
    }
    fn pager(&mut self, x: i32, y: i32, key: &str, page: usize, count: usize, stride: usize) {
        let count = count.max(1);
        let p = page.min(count - 1);
        self.center(x + 70, y + 6, 13, FAINT, &format!("{} / {}", p + 1, count));
        if count > 1 {
            for (dx, sign) in [(0, "<"), (110, ">")] {
                let i = step(p, count, dx == 0) * stride;
                self.button([x + dx, y, 30, 27], sign, "", &format!("{key}:{i}"), false);
            }
        }
    }
    // Last two values specify the line width and number of visible lines.
    fn prose(&mut self, [x, y, w, h]: Box4, size: i32, s: &str, page: usize, key: &str) {
        let mut lines = Vec::new();
        let mut line = String::new();
        let mut used = 0;
        for ch in s.chars() {
            let adv = self.width(&ch.to_string(), size, 0);
            if ch == '\n' || used + adv > w {
                lines.push(std::mem::take(&mut line));
                used = 0;
            }
            if ch != '\n' {
                line.push(ch);
                used += adv;
            }
        }
        lines.push(line);
        let count = lines.len().div_ceil(h as usize);
        let page = page.min(count - 1);
        for (i, line) in lines
            .chunks(h as usize)
            .nth(page)
            .unwrap()
            .iter()
            .enumerate()
        {
            self.text(x, y + i as i32 * (size + 7), size, PAPER, line);
        }
        if count > 1 {
            self.pager(x + w - 140, y + h * (size + 7), key, page, count, 1);
        }
    }
    pub fn viewer(&mut self, g: &Game) {
        self.rect([0, 0, W, H], INK);
        self.rect([0, 0, W, 60], PANEL);
        self.rect([0, 59, W, 1], LINE);
        self.sprite(true, 1, self.frame, 16, 7, 46);
        self.line_fit(71, 10, 191, 18, PAPER, &g.tower.book.title);
        self.line_fit(
            72,
            35,
            184,
            12,
            GOLD,
            &format!("PROJECT    /    {}", g.tower.campaign),
        );
        for (i, &(tab, name)) in TABS.iter().enumerate() {
            let x = 275 + i as i32 * 64;
            let active = tab == g.browser.tab;
            let color = self.browse_row([x, 11, 62, 38], format!("tab:{i}"), active);
            self.center(x + 31, 21, 16, color, name);
        }
        if g.studio {
            self.button([929, 12, 100, 36], "打开工程", "", "project", false);
            self.button([1037, 12, 66, 36], "切塔", "", "towers", false);
        }
        self.button([1111, 12, 77, 36], "重读", "R", "reload", false);
        if g.studio {
            self.button([1196, 12, 69, 36], "退出", "", "quit", false)
        } else {
            self.button([1196, 12, 69, 36], "返回", "", "leave", false)
        }
        for b in [[15, 74, 248, 682], [275, 74, 638, 682], [925, 74, 340, 682]] {
            self.panel(b)
        }
        if g.browser.tab == Map {
            self.map_page(g)
        } else {
            self.database(g)
        }
        if g.notice.is_empty() {
            let help = match g.browser.tab {
                Map => "← → 换层      ↑ ↓ 定位事件      Enter 预听      Del 清空格子      Tab 切页",
                Audio => "↑ ↓ 选择音频      Enter 预听      Esc 回到地图",
                _ => "↑ ↓ 选择      ← → 翻页      点击右侧位置跳转      Esc 回到地图",
            };
            self.bold(23, 772, 14, FAINT, help);
            if !g.browser.preview.is_empty() {
                self.line_fit(
                    945,
                    771,
                    218,
                    14,
                    MINT,
                    &format!("正在预听   {}", g.browser.preview),
                );
                self.button([1170, 764, 90, 30], "停止", "", "stop", true);
            } else {
                self.right(1257, 772, 14, FAINT, "DUSKBELL    /    PROJECT VIEWER")
            }
        }
        if let Some(page) = g.browser.towers {
            self.modal([350, 105, 580, 580], "工程   /   切换塔楼");
            let p = &g.tower.project;
            self.line_fit(
                385,
                202,
                510,
                17,
                PAPER,
                &format!("{}    /    {}", p.title, p.version),
            );
            self.line_fit(385, 234, 510, 14, FAINT, &p.path.display().to_string());
            for (j, (id, file)) in p
                .towers
                .iter()
                .skip(page.saturating_mul(7))
                .take(7)
                .enumerate()
            {
                let y = 277 + j as i32 * 41;
                let c = self.browse_row(
                    [380, y, 520, 39],
                    format!("campaign:{id}"),
                    id == &g.tower.campaign,
                );
                self.line_fit(394, y + 10, 231, 16, c, &p.labels[id]);
                self.line_fit(633, y + 10, 251, 15, FAINT, &format!("{id}    /    {file}"));
            }
            self.pager(570, 569, "towers", page, p.towers.len().div_ceil(7), 1);
            self.button([550, 621, 180, 40], "取消", "Esc", "back", false);
        }
    }
}
