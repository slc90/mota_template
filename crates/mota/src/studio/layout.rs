use super::*;

const ACTIVE: u32 = 0x233d50;
const HOVER: u32 = 0x303957;
const LINES: usize = 17;

pub(super) fn button(a: &mut Art, b: Box4, text: &str, cmd: &str, active: bool) {
    let [x, y, w, h] = b;
    let over = inside(b, a.pointer);
    a.rect(
        b,
        if over {
            HOVER
        } else if active {
            ACTIVE
        } else {
            0x222741
        },
    );
    if active {
        a.rect([x, y + h - 3, w, 3], MINT);
    }
    let c = if over {
        GOLD
    } else if active {
        MINT
    } else {
        PAPER
    };
    a.center(x + w / 2, y + (h - 17) / 2 - 1, 17, c, text);
    a.action(b, cmd);
}

impl Studio {
    pub(super) fn header(&self, a: &mut Art, s: &Source) {
        a.rect([0, 0, W, 68], PANEL);
        a.gem(31, 34, 8, MINT);
        a.bold(52, 20, 24, PAPER, "工程查看器");
        a.text(195, 24, 16, MINT, "只读");
        a.fit(
            252,
            22,
            445,
            19,
            FAINT,
            &format!(
                "{}    /    {}  v{}",
                summary(&s.p.title),
                summary(&s.p.id),
                s.p.version
            ),
        );
        let r = s.r;
        a.fit(
            714,
            23,
            192,
            17,
            BLUE,
            &format!("快照  F{:02}  ·  {} 步", r.floor + 1, r.steps),
        );
        button(a, [920, 14, 92, 39], "返回", "back", false);
        button(a, [1020, 14, 132, 39], "刷新录像", "reload", false);
        button(a, [1160, 14, 96, 39], "退出", "quit", false);
        for (i, label) in TABS.iter().enumerate() {
            button(
                a,
                [24 + 177 * i as i32, 80, 170, 43],
                label,
                &format!("view:{i}"),
                self.view.tab == i,
            );
        }
        let tip = match self.view.tab {
            0 => "方向键选层   确认打开地图",
            1 => "方向键选格   确认跟随首个链接",
            _ => "上下选项   左右翻组   确认首个链接",
        };
        a.text(26, 757, 16, FAINT, tip);
        a.text(582, 757, 16, FAINT, "Tab 切换视图     返回 回到上次跳转前");
        if self.preview.is_empty() {
            a.right(1252, 756, 16, FAINT, "音频  /  未循环播放");
        } else {
            a.fit(
                960,
                756,
                161,
                17,
                MINT,
                &format!("循环  /  {}", self.preview),
            );
            button(a, [1134, 746, 122, 38], "停止音乐", "stop", false);
        }
    }
}

pub(super) struct Book {
    selected: usize,
    pub total: usize,
    rows: Vec<(String, String)>,
    pub doc: Doc,
}

impl Book {
    pub fn new(selected: usize) -> Self {
        Self {
            selected,
            total: 0,
            rows: vec![],
            doc: Doc::default(),
        }
    }

    pub fn entry(&mut self, title: &str, note: &str) -> bool {
        let i = self.total;
        self.total += 1;
        if i / ROWS == self.selected / ROWS {
            self.rows.push((title.into(), note.into()));
        }
        i == self.selected
    }

    pub fn list(&self, a: &mut Art, v: View) {
        a.rect([24, 138, 474, 596], PANEL);
        if v.tab == 4 {
            for (i, k) in KINDS.iter().enumerate() {
                button(
                    a,
                    [32 + i as i32 * 92, 146, 88, 35],
                    k,
                    &format!("kind:{i}"),
                    v.kind == i,
                );
            }
        } else {
            a.bold(
                42,
                154,
                18,
                MINT,
                &format!("{}    /    {}", TABS[v.tab], self.total),
            );
            match v.tab {
                3 => a.right(478, 155, 16, FAINT, "新 → 旧  ·  至多 256 条"),
                5 | 6 => button(a, [346, 146, 141, 35], "重扫音频", "rescan", false),
                _ => (),
            }
        }
        let start = self.selected / ROWS * ROWS;
        for (i, (title, note)) in self.rows.iter().enumerate() {
            let y = 188 + i as i32 * 49;
            let b = [33, y, 456, 47];
            let sel = i + start == self.selected;
            if sel {
                a.rect(b, ACTIVE);
                a.rect([33, y, 3, 47], MINT);
            } else if inside(b, a.pointer) {
                a.rect(b, HOVER);
            }
            a.fit(
                49,
                y + 3,
                425,
                18,
                if sel { MINT } else { PAPER },
                &summary(title),
            );
            a.fit(49, y + 25, 425, 15, FAINT, &summary(note));
            a.action(b, format!("row:{}", start + i));
        }
        if self.total == 0 {
            if v.tab == 5 {
                a.gem(261, 361, 9, MINT);
                a.center(261, 390, 20, MINT, "未发现引用问题");
                a.center(261, 425, 16, FAINT, "检查范围和数据量见右栏");
            } else {
                a.center(261, 395, 19, FAINT, "暂无记录");
            }
            return;
        }
        if start > 0 {
            button(a, [36, 686, 114, 36], "上一组", "left", false);
        }
        a.center(
            261,
            695,
            16,
            FAINT,
            &format!(
                "{} / {}",
                start / ROWS + 1,
                self.total.max(1).div_ceil(ROWS)
            ),
        );
        if start + ROWS < self.total {
            button(a, [372, 686, 114, 36], "下一组", "right", false);
        }
    }
}

pub(super) fn summary(s: &str) -> String {
    s.chars()
        .take(90)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect()
}

#[derive(Default)]
pub(super) struct Doc(Vec<(String, u32, String)>);

impl Doc {
    pub fn line(&mut self, c: u32, text: impl Into<String>) {
        self.0.push((text.into(), c, String::new()));
    }

    pub fn link(&mut self, text: impl Into<String>, cmd: impl Into<String>) {
        self.0.push((text.into(), BLUE, cmd.into()));
    }

    pub fn primary(&self) -> Option<&str> {
        self.0
            .iter()
            .find(|(_, _, cmd)| !cmd.is_empty())
            .map(|(_, _, cmd)| cmd.as_str())
    }

    pub fn paint(&self, a: &mut Art, v: View) {
        let x = if v.tab < 2 { 816 } else { 512 };
        let w = 1256 - x;
        a.rect([x, 138, w, 596], PANEL);
        let mut lines = Vec::new();
        for (text, color, cmd) in &self.0 {
            let mut run = String::new();
            let mut width = 0;
            for ch in text.chars().filter(|&c| c != '\r') {
                let mut bytes = [0; 4];
                let step = a.width(ch.encode_utf8(&mut bytes), 18, 0);
                if ch == '\n' || width + step > w - 66 {
                    lines.push((std::mem::take(&mut run), *color, cmd));
                    width = 0;
                }
                if ch != '\n' {
                    run.push(ch);
                    width += step;
                }
            }
            lines.push((run, *color, cmd));
        }
        let pages = lines.len().max(1).div_ceil(LINES);
        let page = v.page.min(pages - 1);
        if lines.is_empty() {
            a.center(x + w / 2, 405, 19, FAINT, "此分类暂无详情");
        }
        for (i, (text, c, cmd)) in lines.iter().skip(page * LINES).take(LINES).enumerate() {
            let y = 155 + 30 * i as i32;
            if !cmd.is_empty() {
                let b = [x + 12, y, w - 24, 28];
                a.rect(
                    b,
                    if inside(b, a.pointer) {
                        HOVER
                    } else {
                        0x202944
                    },
                );
                a.action(b, cmd.as_str());
                a.right(x + w - 23, y + 4, 16, BLUE, "›");
            }
            a.text(x + 23, y + 4, 18, *c, text);
        }
        a.rect([x + 16, 673, w - 32, 1], LINE);
        if page > 0 {
            button(
                a,
                [x + 14, 686, 106, 36],
                "上一页",
                &format!("page:{}", page - 1),
                false,
            );
        }
        a.center(
            x + w / 2,
            695,
            16,
            FAINT,
            &format!("详情  {} / {}", page + 1, pages),
        );
        if page + 1 < pages {
            button(
                a,
                [1136, 686, 106, 36],
                "下一页",
                &format!("page:{}", page + 1),
                false,
            );
        }
    }
}
