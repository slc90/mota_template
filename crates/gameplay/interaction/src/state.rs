use bevy::prelude::*;
use std::collections::VecDeque;

/// 接触目标后，等待对应的后续流程决定是否进入剧情。
#[derive(Reflect, PartialEq, Eq)]
pub enum StepTarget {
    /// 先处理落脚时触发的行走伤害。
    Hazard(mota_map_index::InstanceHandle),
    /// 正在接触该对象。
    Contact(mota_map_index::InstanceHandle),
    /// 等待机关联动完成。
    Mechanism(mota_map_index::InstanceHandle),
    /// 门已经打开，等待对应的开门事件。
    Opened(mota_map_index::InstanceHandle),
    /// 已经获胜，等待怪物的击败事件。
    Victory(mota_map_index::InstanceHandle),
    /// 本目标已处理完。
    Done,
}

/// 按本层对象顺序处理同一步触发的交互。
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct StepInteractions {
    /// 发起这一步时勇士所在的方格，落脚拾取时仍指向上一个方格。
    pub origin: mota_grid::GridPosition,
    /// 已发出、尚未处理完的交互目标。
    pub current: StepTarget,
    /// 其余目标，在前一个交互结束后依次取出。
    pub remaining: VecDeque<mota_map_index::InstanceHandle>,
}
