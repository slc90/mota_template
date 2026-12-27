use bevy::prelude::*;
use mota_map_index::InstanceHandle;
use std::collections::{HashSet, VecDeque};

/// 一局中的勇士和跨楼层变化。场景重建只应用结果，不重复触发事件。
#[derive(Resource, Default)]
pub struct Adventure {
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
