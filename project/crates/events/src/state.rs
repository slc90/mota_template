use bevy::prelude::*;
use mota_map_index::InstanceHandle;
use std::collections::{HashSet, VecDeque};

/// 当前占用勇士操作权的流程。落脚触发事件时，直接将操作权交给对应流程。
#[derive(Default, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeroControl {
    /// 玩家可以自由行动。
    #[default]
    Free,
    /// 还未完成移动和落脚结算。
    Moving,
    /// 正在执行剧情。
    Story,
    /// 正在战斗。
    Battle,
    /// 正在切换楼层。
    Travel,
}

/// 制作者对游戏内菜单的限制，独立于勇士当前的操作状态。
#[derive(Default, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAccess {
    /// 自由行动时允许打开菜单。
    #[default]
    Allowed,
    /// 禁止打开菜单，直到事件重新允许。
    Forbidden,
}

/// 一局中的勇士和跨楼层变化。场景重建只应用结果，不重复触发事件。
#[derive(Resource, Reflect, Default)]
#[reflect(Resource)]
pub struct Adventure {
    /// 勇士的操作状态。
    pub control: HeroControl,
    /// 本局的菜单许可。
    pub menu_access: MenuAccess,
    /// 勇士生命。
    pub health: u32,
    /// 勇士防御。
    pub defense: u32,
    /// 金币。
    pub gold: u32,
    /// 经验。
    pub experience: u32,
    /// 未消耗的黄钥匙。
    pub keys: u32,
    /// 勇士是否持有宝剑。
    pub sword: bool,
    /// 已消失的怪物、道具和已开启的门。
    pub removed: HashSet<InstanceHandle>,
    /// 跨楼层移动的落脚对象，交给场景切换系统消费。
    pub destination: Option<InstanceHandle>,
    /// 待展示的对话，关闭对话时移除首条。
    pub dialogue: VecDeque<&'static str>,
}

impl Adventure {
    /// 从起始地图上的勇士取得本局的初值。
    pub fn new(stats: mota_project_database::characters::InitialStats) -> Self {
        Self {
            health: stats.health,
            defense: stats.defense,
            experience: stats.experience,
            gold: stats.gold,
            ..default()
        }
    }

    /// 已发起的对话和传送在交接控制权前也要阻止打开菜单。
    pub fn can_open_menu(&self) -> bool {
        self.control == HeroControl::Free
            && self.menu_access == MenuAccess::Allowed
            && self.dialogue.is_empty()
            && self.destination.is_none()
    }
}

pub(super) fn apply_changes(
    state: Res<Adventure>,
    objects: Query<(Entity, Ref<InstanceHandle>)>,
    mut commands: Commands,
) {
    for (entity, id) in &objects {
        if (id.is_added() || state.is_changed()) && state.removed.contains(&*id) {
            commands.entity(entity).despawn();
        }
    }
}
