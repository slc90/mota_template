use bevy::prelude::*;
use mota_project_database::characters::Facing;
use std::collections::VecDeque;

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
    Shopping(crate::ShopVisit),
    /// 正在执行剧情。
    Story,
    /// 战败后不再接受本局操作。
    Defeated,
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
    /// 是否持有楼层传送器。
    pub teleporter: bool,
}

/// 依次等待展示的对话，关闭当前对话时移除首条。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct DialogueQueue(pub VecDeque<String>);

/// 换层事件确定的落脚目标。
#[derive(Reflect, Clone, Copy, Debug)]
pub enum TravelTarget {
    /// 楼梯等对象所在的方格。
    Object(Entity),
    /// 楼层传送器在目标地图上的固定落脚点。
    Floor(Entity),
}

/// 等待场景切换系统处理的落脚目标。
#[derive(Resource, Default, Reflect)]
#[reflect(Resource)]
pub struct PendingTravel(pub Option<TravelTarget>);

/// 为新游戏建立勇士的操作状态、背包和各项全局状态。
pub fn begin_game(world: &mut World, hero: Entity) {
    world
        .entity_mut(hero)
        .insert((HeroControl::Free, Inventory::default()));
    world.insert_resource(MenuAccess::Allowed);
    world.insert_resource(crate::ShopPurchases::default());
    world.insert_resource(DialogueQueue::default());
    world.insert_resource(PendingTravel::default());
}

impl HeroControl {
    /// 地图输入需要等待对话和传送交还操作权。
    pub fn can_act(&self, dialogue: &DialogueQueue, travel: &PendingTravel) -> bool {
        *self == Self::Free && dialogue.0.is_empty() && travel.0.is_none()
    }
}

/// 一段连续行走中仍按住的方向，以及尚未用于迈步的最后一次按键。
#[derive(Component, Reflect, Default)]
#[reflect(Component)]
pub struct DirectionKeys {
    held: Vec<Facing>,
    pending: Option<Facing>,
}

impl DirectionKeys {
    /// 起步的按键已经生效，松开后不额外走一步。
    pub fn starting(direction: Facing) -> Self {
        Self {
            held: vec![direction],
            pending: None,
        }
    }

    /// 行走途中只保留最近一次按下的方向，当前步仍按原方向走完。
    pub fn press(&mut self, direction: Facing) {
        self.release(direction);
        self.held.push(direction);
        self.pending = Some(direction);
    }

    /// 松开后不再连走，尚未走出的点按仍有效。
    pub fn release(&mut self, direction: Facing) {
        self.held.retain(|&key| key != direction);
    }

    /// 落脚时优先消费点按，再沿仍按住的最后一个方向连走。
    pub fn take_next(&mut self) -> Option<Facing> {
        self.pending.take().or_else(|| self.held.last().copied())
    }
}

/// 接触目标后，等待对应的后续流程决定是否进入剧情。
#[derive(Reflect, PartialEq, Eq)]
pub enum StepTarget {
    /// 正在接触该对象。
    Contact(mota_map_index::InstanceHandle),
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
    /// 已发出、尚未处理完的交互目标。
    pub current: StepTarget,
    /// 其余目标，在前一个交互结束后依次取出。
    pub remaining: VecDeque<mota_map_index::InstanceHandle>,
}

/// 勇士背包中供玩家查看的物品。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Possession {
    /// 楼层传送器。
    Teleporter,
    /// 黄钥匙及剩余数量。
    YellowKeys(u32),
    /// 祭坛的宝剑。
    Sword,
}

impl Inventory {
    /// 按物品栏顺序列出当前持有的物品。
    pub fn items(&self) -> impl Iterator<Item = Possession> {
        [
            self.teleporter.then_some(Possession::Teleporter),
            (self.yellow_keys > 0).then_some(Possession::YellowKeys(self.yellow_keys)),
            self.sword.then_some(Possession::Sword),
        ]
        .into_iter()
        .flatten()
    }
}
