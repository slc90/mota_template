/// 选档入口和确认时执行的操作。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum RecordMode {
    /// 从标题界面读档。
    TitleLoad,
    /// 保存当前进度。
    Save,
    /// 在游戏中读档。
    Load,
}

/// 当前档位的可用情况。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum SlotState {
    /// 没有任何存档。
    NoSaves,
    /// 此位置未使用。
    Empty,
    /// 可以读取存档。
    Saved,
    /// 存档文件无法读取。
    Unreadable,
}

/// 当前占用选档按键的提示框。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub enum Prompt {
    /// 选档中。
    None,
    /// 正在选择是否继续，默认选中取消。
    Confirm {
        /// 是否选中左侧的确认按钮。
        accept: bool,
    },
    /// 操作失败，等待关闭提示。
    Failure,
}

/// 存读档画面状态，图形和无窗口模式共用。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "schema", derive(serde::Serialize, schemars::JsonSchema))]
pub struct Records {
    /// 本次选档的用途。
    pub mode: RecordMode,
    /// 从 1 开始的档位编号。
    pub slot: u16,
    /// 当前档位的可用情况。
    pub state: SlotState,
    /// 当前提示框。
    pub prompt: Prompt,
}

impl Records {
    /// 打开选档界面。按键分派结束前由存档模块定位本次的默认档位。
    pub fn open(mode: RecordMode) -> crate::Screen {
        crate::Screen::Records(Self {
            mode,
            slot: 1,
            state: SlotState::Empty,
            prompt: Prompt::None,
        })
    }
}
