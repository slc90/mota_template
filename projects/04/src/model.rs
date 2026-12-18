#[derive(Default, Debug, PartialEq, Eq, Clone, Copy)]
pub enum Page {
    #[default]
    Title,
    Play,
    Pause,
    Help,
    Book,
    End,
    Time,
    Log,
}
#[derive(Default)]
pub struct Screen {
    pub page: Page,
    pub scene: usize,
    pub names: Vec<String>,
    pub can_resume: bool,
    pub intro: String, // 场景简介约40字，标题选中时和暂停时显示
    pub floor: usize,  // 从1开始
    pub title: String, // 当前地图
    pub goal: String,
    pub optional: String,
    pub hint: String, // 主目标 / 可选目标 / 本层提示 各≤32字
    pub turn: u32,
    pub hp: i32,
    pub gold: i32,
    pub weight: i32,
    pub capacity: i32,
    pub alarm: bool,
    pub bag: Vec<(usize, String)>, // 图块,名字，每件最少1重，上限6
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
    pub player: usize,
    pub selected: usize,
    pub inspect: Vec<String>, // 首行标题+最多3行各15字
    pub actions: Vec<String>, // ≤6行每行≤14字，末条可含翻页
    pub notice: String,       // 临时消息 ≤28字
    pub log: Vec<String>,     // 当前步从因到果带序号，右栏前8行，每行≤32字
    pub detail: Vec<String>,  // Log 详情或 Book 手册，每页≤10行每行≤38字
    pub part: usize,
    pub parts: usize, // 日志/手册页码，从1开始
    pub branch: usize,
    pub branches: usize, // 分支编号从1开始
    pub step: usize,
    pub total: usize,
    pub playing: bool,
    pub aligned: Option<[usize; 2]>,
    pub speed: usize, // 进度0..total, 倍率1 2 4 8
    pub ending: String,
    pub medals: Vec<String>, // ≤75字结局正文， 4个≤10字评价
}
#[derive(Default)]
pub struct Cell {
    pub ground: usize,
    pub icons: Vec<usize>, // 从底到顶，含玩家
    pub seen: bool,        // 目击范围
    pub name: String,      // 悬停提示
}
