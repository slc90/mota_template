//! Read-only search desk. Commands use zero-based indices; the host owns all state.
use mota::paint::{Art, Box4, inside};

mod table;
mod ticket;

pub const PAGE: usize = 8;

#[derive(Clone, Debug, Default)]
pub struct Desk {
    pub scenes: [String; 3],
    pub scene: usize,
    pub budgets: [String; 3],
    pub budget: usize,
    /// 0 = frontier, 1 = behavior representatives, 2 = evidence.
    pub tab: usize,
    pub pin: Option<(usize, usize)>,
    pub selected: usize,
    /// All rows in this tab, not just the visible page.
    pub rows: Vec<Row>,
    pub counts: [usize; 3],
    /// Empty before the first search for these settings.
    pub stop: String,
    pub stats: String,
    pub limits: String,
    pub busy: bool,
    pub notice: String,
}

#[derive(Clone, Debug, Default)]
pub struct Row {
    pub title: String,
    /// Natural units (not signed objective scores): steps, HP, gold, quiet, extra task.
    pub metrics: [i64; 5],
    pub tags: String,
    pub detail: String,
    pub playable: bool,
}

const NIGHT: u32 = 0x101b2b;
const DECK: u32 = 0x163144;
const TILE: u32 = 0x20455a;
const RIM: u32 = 0x397080;
const SEA: u32 = 0x186166;
const MINT: u32 = 0x90f3d1;
const CLOUD: u32 = 0xb8d9dc;
const PAPER: u32 = 0xfff3d4;
const GOLD: u32 = 0xffcb6d;
const CORAL: u32 = 0xff9982;
const TABS: [&str; 3] = ["帕累托前沿", "策略代表", "可疑证据"];
const AXES: [&str; 5] = ["步数", "余 HP", "余金币", "安静", "额外任务"];
const CENTERS: [i32; 5] = [258, 335, 413, 483, 566];

pub fn draw(a: &mut Art, v: &Desk, tick: usize) {
    a.reset(tick);
    a.rect([0, 0, 1280, 800], NIGHT);
    let tab = v.tab.min(2);
    let selected = v.selected.min(v.rows.len().saturating_sub(1));
    heading(a, v, tick);
    controls(a, v);
    table::list(a, v, tab, selected);
    ticket::draw(a, v, tab, selected);
    a.rect([32, 749, 1216, 1], RIM);
    a.gem(41, 773, 5, GOLD);
    a.text(
        58,
        764,
        16,
        PAPER,
        "仅对本次预算内发现的路线作比较。未找到不代表无解，前沿也不保证全局最优。",
    );
    a.right(
        1246,
        764,
        16,
        CLOUD,
        "↑ ↓ 选行     Tab 切页     T 对照     Enter 播放",
    );
}

fn heading(a: &mut Art, v: &Desk, tick: usize) {
    // A wax-sealed express letter, drawn without any game assets.
    for (i, w) in [21, 15, 9].into_iter().enumerate() {
        a.rect([54 - w, 30 + i as i32 * 7, w, 3], GOLD);
    }
    a.rect([59, 23, 44, 30], PAPER);
    for j in 0..11 {
        for x in [59 + j * 2, 101 - j * 2] {
            a.rect([x, 25 + j, 2, 2], 0xb0875a);
            a.rect([x, 49 - j, 2, 1], 0xd5ad76);
        }
    }
    a.gem(81, 37, 7, 0xb83e42);
    a.gem(81, 36, 3, CORAL);
    a.bold(122, 20, 33, PAPER, "路线研究室");
    a.bold(305, 29, 19, MINT, "/   EXPLORER");
    if v.notice.is_empty() && !v.busy {
        for i in 0..62 {
            a.rect([489 + i * 10, 38, 5, 1], RIM);
        }
        for x in [486, 686, 898, 1108] {
            a.gem(x, 38, 6, SEA);
            a.gem(x, 38, 3, MINT);
        }
    } else {
        let message = if v.notice.is_empty() {
            "正在探索，请稍候…"
        } else {
            &v.notice
        };
        a.gem(
            490,
            38,
            if v.busy { 4 + (tick / 3 % 4) as i32 } else { 5 },
            GOLD,
        );
        a.fit(508, 28, 600, 18, GOLD, message);
    }
    button(a, [1140, 17, 108, 42], "退出", "desk:back", false);
}

fn button(a: &mut Art, b: Box4, label: &str, cmd: &str, accent: bool) {
    let [x, y, w, h] = b;
    let hot = !cmd.is_empty() && inside(b, a.pointer);
    let (bg, fg, edge) = if cmd.is_empty() {
        (DECK, 0x96acb3, RIM)
    } else if hot {
        (GOLD, NIGHT, PAPER)
    } else if accent {
        (MINT, NIGHT, PAPER)
    } else {
        (TILE, PAPER, RIM)
    };
    a.rect(b, bg);
    a.border(b, edge);
    let n = if h > 42 { 19 } else { 17 };
    let top = y + (h - n) / 2 - 1;
    if a.width(label, n, 1) > w - 12 {
        a.fit(x + 6, top, w - 12, n, fg, label);
    } else {
        a.center(x + w / 2, top, n, fg, label);
    }
    if !cmd.is_empty() {
        a.action(b, cmd);
    }
}

fn controls(a: &mut Art, v: &Desk) {
    a.rect([32, 78, 1216, 111], DECK);
    a.border([32, 78, 1216, 111], RIM);
    for (label, key, x, width, index, choices) in [
        ("场景", "scene", 50, 142, v.scene, &v.scenes),
        ("预算", "budget", 581, 109, v.budget, &v.budgets),
    ] {
        a.bold(x, 104, 17, CLOUD, label);
        for (i, title) in choices.iter().enumerate() {
            let b = [x + 52 + (width + 8) * i as i32, 92, width, 42];
            let cmd = format!("desk:{key}:{i}");
            button(a, b, title, if v.busy { "" } else { &cmd }, i == index);
            if i == index {
                a.rect([b[0] + 4, 134, width - 8, 3], GOLD);
            }
        }
    }
    let (title, cmd) = if v.busy {
        ("搜索中…", "")
    } else if v.stop.is_empty() {
        ("开始搜索", "desk:search")
    } else {
        ("重新搜索", "desk:search")
    };
    button(a, [1008, 90, 222, 46], title, cmd, true);
    a.rect([50, 146, 1180, 1], RIM);
    a.fit(50, 159, 437, 16, CLOUD, &v.limits);
    let state = if v.busy {
        "搜索中".into()
    } else if v.stop.is_empty() {
        "等待搜索".into()
    } else {
        format!("停止：{}", v.stop)
    };
    a.fit(503, 159, 239, 16, GOLD, &state);
    a.fit(752, 159, 478, 16, CLOUD, &v.stats);
}
