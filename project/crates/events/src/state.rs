use bevy::prelude::*;
use mota_map_index::InstanceHandle;
use std::collections::{HashSet, VecDeque};

/// 当前占用勇士操作权的流程。落脚触发事件时，直接将操作权交给对应流程。
#[derive(Component, Default, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[reflect(Component)]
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
#[derive(Resource, Default, Reflect, Debug, Clone, Copy, PartialEq, Eq)]
#[reflect(Resource)]
pub enum MenuAccess {
    /// 自由行动时允许打开菜单。
    #[default]
    Allowed,
    /// 禁止打开菜单，直到事件重新允许。
    Forbidden,
}

/// 勇士随身携带的物品。
#[derive(Component, Default, Reflect)]
#[reflect(Component)]
pub struct Inventory {
    /// 未消耗的黄钥匙。
    pub yellow_keys: u32,
    /// 是否已取得祭坛的宝剑。
    pub sword: bool,
}

/// 依次等待展示的对话，关闭当前对话时移除首条。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct DialogueQueue(pub VecDeque<String>);

/// 等待场景切换系统处理的落脚对象。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct PendingTravel(pub Option<InstanceHandle>);

#[derive(Resource, Default)]
pub(super) struct RemovedObjects(pub HashSet<InstanceHandle>);

/// 为新游戏建立勇士的操作状态、背包和各项全局状态。
pub fn begin_game(world: &mut World, hero: Entity) {
    world
        .entity_mut(hero)
        .insert((HeroControl::Free, Inventory::default()));
    world.insert_resource(MenuAccess::Allowed);
    world.insert_resource(DialogueQueue::default());
    world.insert_resource(PendingTravel::default());
    world.insert_resource(RemovedObjects::default());
}

pub(super) fn apply_changes(
    removed: Res<RemovedObjects>,
    objects: Query<(Entity, Ref<InstanceHandle>)>,
    mut commands: Commands,
) {
    for (entity, id) in &objects {
        if (id.is_added() || removed.is_changed()) && removed.0.contains(&*id) {
            commands.entity(entity).despawn();
        }
    }
}
