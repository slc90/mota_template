use bevy::prelude::*;
use mota_event::{Action, Describe};

/// 当前占用勇士操作权的流程。落脚触发事件时，直接将操作权交给对应流程。
#[derive(Component, Default, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[reflect(Component)]
pub enum HeroControl {
    /// 玩家可以自由行动。
    #[default]
    Free,
    /// 还未完成移动和落脚结算。
    Moving,
    /// 等待本次接触或落脚触发的交互。
    Interacting,
    /// 在金币商店选择属性或等待本次交易结束。
    Shopping,
    /// 正在执行剧情。
    Story,
    /// 战败后不再接受本局操作。
    Defeated,
    /// 正在切换楼层。
    Travel,
}

/// 制作者对游戏内菜单的限制，独立于勇士当前的操作状态。
#[derive(
    serde::Serialize,
    serde::Deserialize,
    Resource,
    Default,
    Reflect,
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
)]
#[reflect(Resource)]
pub enum MenuAccess {
    /// 自由行动时允许打开菜单。
    #[default]
    Allowed,
    /// 禁止打开菜单，直到事件重新允许。
    Forbidden,
}

/// 在事件流程中更改本局的菜单许可。
pub struct SetMenuAccess(pub MenuAccess);

impl Describe for SetMenuAccess {
    fn describe(&self) -> String {
        match self.0 {
            MenuAccess::Allowed => "允许打开游戏内菜单",
            MenuAccess::Forbidden => "禁止打开游戏内菜单",
        }
        .into()
    }
}

impl<M: mota_event::GameEvent> Action<M> for SetMenuAccess {
    type Params = ResMut<'static, MenuAccess>;

    fn execute(&self, _: &M, mut state: ResMut<MenuAccess>) -> Result {
        *state = self.0;
        Ok(())
    }
}
