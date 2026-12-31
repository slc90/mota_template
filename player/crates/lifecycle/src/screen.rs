use bevy::{ecs::schedule::ScheduleLabel, prelude::*};

/// 开始新游戏的开场流程完成时运行。由 Player 装配本局的创建流程。
#[derive(ScheduleLabel, Clone, Debug, Hash, PartialEq, Eq)]
pub struct StartGame;

/// 标题菜单的选项。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum TitleChoice {
    /// 创建新的一局。
    Start,
    /// 从存档继续游玩。
    Load,
    /// 调整游戏设置。
    Settings,
    /// 选择要播放的录像。
    Replay,
    /// 退出游戏。
    Exit,
}

/// 游戏设置中当前选中的一项。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum Setting {
    /// 音乐音量。
    Music,
    /// 音效音量。
    Sound,
    /// 语音音量。
    Voice,
    /// 画面缩放。
    Scale,
    /// 显示地图伤害。
    MapDamage,
    /// 显示攻击临界。
    AttackCritical,
    /// 显示行走伤害。
    WalkDamage,
}

/// 游戏内可选择的功能。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum GameMenuChoice {
    /// 查看本层怪物和战斗损失。
    MonsterHandbook,
    /// 回顾对话和线索。
    DialogueBook,
    /// 查看勇士持有的物品。
    Items,
    /// 查看和更换装备。
    Equipment,
    /// 保存本局进度。
    Save,
    /// 从存档继续游玩。
    Load,
    /// 在右栏查看和调整游戏设置。
    Settings,
}

/// 物品菜单的按键焦点。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum ItemFocus {
    /// 左侧菜单。
    #[default]
    Sidebar,
    /// 右栏的分类和物品列表。
    List,
}

/// 切换焦点时保留的物品选择。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub struct ItemSelection {
    /// 当前操作区域。
    pub focus: ItemFocus,
    /// 分类标签序号。
    pub category: usize,
    /// 分类中的物品序号。
    pub index: usize,
}

/// 装备菜单中的部位和待确认的选项序号。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub struct EquipmentSelection {
    /// 当前部位的显示序号。
    pub slot: usize,
    /// 选择替换或卸下时的行号，选择部位时为空。
    pub choice: Option<usize>,
}

/// 当前接收操作的画面及其选中项。
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// 每次启动都从标题界面开始。
    Title(TitleChoice),
    /// 标题菜单打开的独立设置页。
    TitleSettings(Setting),
    /// 新游戏开场，地图尚未创建。
    Opening,
    /// 游玩中。
    Playing,
    /// 角色选择窗口中高亮的条目。
    Characters(usize),
    /// 从标题界面打开的录像，只接受回放控制。
    Replay,
    /// 游戏内菜单，空列表没有选中项。
    GameMenu(Option<GameMenuChoice>),
    /// 键盘正在操作游戏内菜单右栏的设置项。
    GameSettings(Setting),
    /// 在菜单右栏浏览怪物，记录从零开始的条目序号。
    MonsterHandbook(usize),
    /// 对话手册的阅读位置。
    DialogueBook(BookSelection),
    /// 在菜单右栏预览或操作物品。
    Items(ItemSelection),
    /// 在右栏选择部位或替换装备。
    Equipment(EquipmentSelection),
    /// 楼层选择界面正在预览的地图根实体。
    FloorSelect(Entity),
    /// 正在选择存档位或操作提示框。
    Records(crate::Records),
    /// 本局结束，保留最后的地图和状态栏。
    GameOver,
    /// 已请求退出。
    Exiting,
}

/// 需要在游戏内菜单打开时暂停的地图系统。
#[derive(SystemSet, Clone, Debug, Hash, PartialEq, Eq)]
pub struct MapActivity;

impl Screen {
    /// 地图画面跟随预览选择，游戏规则仍以勇士所在楼层为准。
    pub fn displayed_map(self, current: Entity) -> Entity {
        match self {
            Self::FloorSelect(root) => root,
            _ => current,
        }
    }
}

/// 在无窗口主循环中使用同一套操作和游戏规则。
#[derive(Resource)]
pub struct Headless;

/// 对话手册当前标签。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum BookTab {
    /// 按时间倒序列出对话。
    #[default]
    Talks,
    /// 已解锁的提示。
    Clues,
}

/// 目录和正文共用的阅读位置。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub struct BookSelection {
    /// 当前标签。
    pub tab: BookTab,
    /// 当前目录条目，从零开始。
    pub entry: usize,
    /// 正文页码，从零开始。
    pub page: usize,
    /// 正在回听时选中的页内台词，浏览目录时为空。
    pub line: Option<usize>,
}
