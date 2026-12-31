use bevy::prelude::*;
use mota_characters::Hero;
use mota_event::{Action, Condition};
use mota_interaction::{Sourced, hero_component};
use mota_items::{Gear, Remedy, StoryItem, Tool, Treasure};
use std::collections::{BTreeMap, BTreeSet};

/// 勇士随身携带的物品。
#[derive(serde::Serialize, serde::Deserialize, Clone, Component, Default, Reflect)]
#[reflect(Component, Serialize, Deserialize)]
pub struct Inventory {
    /// 主动道具的剩余份数。
    pub tools: BTreeMap<Tool, u32>,
    /// 未消耗的黄钥匙。
    pub yellow_keys: u32,
    /// 当前持有的剧情物品，同一件只保留一份。
    pub story: BTreeSet<StoryItem>,
    /// 楼层传送器数量。
    pub teleporter: u32,
    /// 持有即生效的宝物，同种宝物只生效一次。
    pub treasures: BTreeMap<Treasure, u32>,
    /// 尚未穿戴的装备和件数。
    pub gear: BTreeMap<Gear, u32>,
    /// 按种类保存尚未用完的解药。
    pub remedies: BTreeMap<Remedy, u32>,
}

/// 勇士背包中供玩家查看的物品。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Possession {
    /// 主动道具及剩余份数。
    Tool(Tool, u32),
    /// 楼层传送器。
    Teleporter(u32),
    /// 持续生效的宝物。
    Treasure(Treasure, u32),
    /// 黄钥匙及剩余数量。
    YellowKeys(u32),
    /// 剧情物品。
    Story(StoryItem),
    /// 未穿戴的装备及件数。
    Gear(Gear, u32),
    /// 解药及剩余份数。
    Remedy(Remedy, u32),
}

impl Inventory {
    /// 按物品栏顺序列出当前持有的物品。
    pub fn items(&self) -> impl Iterator<Item = Possession> {
        (self.teleporter > 0)
            .then_some(Possession::Teleporter(self.teleporter))
            .into_iter()
            .chain(
                self.treasures
                    .iter()
                    .map(|(&kind, &count)| Possession::Treasure(kind, count)),
            )
            .chain((self.yellow_keys > 0).then_some(Possession::YellowKeys(self.yellow_keys)))
            .chain(self.story.iter().copied().map(Possession::Story))
            .chain(
                self.tools
                    .iter()
                    .map(|(&kind, &count)| Possession::Tool(kind, count)),
            )
            .chain(
                self.gear
                    .iter()
                    .map(|(&item, &count)| Possession::Gear(item, count)),
            )
            .chain(
                self.remedies
                    .iter()
                    .map(|(&kind, &count)| Possession::Remedy(kind, count)),
            )
    }
}

/// 将物品加入剧情栏。
#[derive(Action)]
#[viewer("获得{0}")]
pub struct GiveStory(pub StoryItem);
impl<M: Sourced> Action<M> for GiveStory {
    type Params = Single<'static, 'static, &'static mut Inventory, With<Hero>>;
    fn execute(&self, _: &M, mut inventory: Single<&mut Inventory, With<Hero>>) -> Result {
        inventory.story.insert(self.0);
        Ok(())
    }
}

/// 判断当前是否持有指定剧情物品。
pub struct HasStory(pub StoryItem);
impl<M: Sourced> Condition<M> for HasStory {
    fn check(&self, _: &M, w: &World) -> bool {
        hero_component::<Inventory>(w).is_some_and(|bag| bag.story.contains(&self.0))
    }
}

/// 交出剧情物品，接受人由剧情指定。
#[derive(Action)]
#[viewer("将{item}交还{recipient}")]
pub struct ReturnStory {
    /// 交出的物品。
    pub item: StoryItem,
    /// 事件中接收物品的人物称呼。
    pub recipient: &'static str,
}
impl<M: Sourced> Action<M> for ReturnStory {
    type Params = Single<'static, 'static, &'static mut Inventory, With<Hero>>;
    fn execute(&self, _: &M, mut inventory: Single<&mut Inventory, With<Hero>>) -> Result {
        inventory.story.remove(&self.item);
        Ok(())
    }
}

/// 勇士持有黄钥匙。
pub struct HasKey;
impl<M: Sourced> Condition<M> for HasKey {
    fn check(&self, _: &M, w: &World) -> bool {
        hero_component::<Inventory>(w).is_some_and(|bag| bag.yellow_keys > 0)
    }
}
