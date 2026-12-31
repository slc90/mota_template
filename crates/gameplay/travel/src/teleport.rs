use crate::{PendingTravel, TravelTarget};
use bevy::{
    ecs::system::{SystemParam, SystemParamItem},
    prelude::*,
};
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_event::{Action, GameEvent};
use mota_inventory::Inventory;
use mota_maps::Destination;

/// 勇士本局实际到达过这张地图。预览不会添加此标记。
#[derive(Component, Reflect)]
#[reflect(Component)]
pub struct Visited;

/// 样板允许在本局去过的所有楼层之间传送，菜单和确认事件共用这份范围。
#[derive(SystemParam)]
pub struct Destinations<'w, 's> {
    inventory: Query<'w, 's, &'static Inventory, With<Hero>>,
    floors: Query<'w, 's, (Entity, &'static Destination, &'static Name), With<Visited>>,
}

impl Destinations<'_, '_> {
    /// 勇士是否持有楼层传送器。
    fn unlocked(&self) -> bool {
        self.inventory.single().is_ok_and(|bag| bag.teleporter > 0)
    }

    /// 打开楼传和确认传送时检查同一份访问记录。
    pub fn contains(&self, root: Entity) -> bool {
        self.unlocked() && self.floors.contains(root)
    }

    /// 按塔和楼层排列可供选择的目标。
    pub fn list(&self) -> Vec<(Entity, &Destination, &Name)> {
        if !self.unlocked() {
            return Vec::new();
        }
        let mut entries: Vec<_> = self.floors.iter().collect();
        entries.sort_by_key(|(_, floor, _)| (floor.tower, floor.order));
        entries
    }
}

/// 玩家确认使用楼层传送器，目标是选中楼层的根实体。
#[derive(Message, GameEvent, Clone, Copy)]
pub struct Teleport(pub Entity);

impl mota_event::SaveEvent for Teleport {
    type Data = mota_map_index::MapId;

    fn save(&self, world: &World) -> Result<Self::Data> {
        Ok(*world
            .get::<Self::Data>(self.0)
            .ok_or("楼传目标缺少地图编号")?)
    }
    fn load(map: Self::Data, maps: &[Entity]) -> Result<Self> {
        Ok(Self(*maps.get(map.0).ok_or("找不到存档中的楼传目标")?))
    }
}

/// 传送到所选楼层的固定落脚点。
#[derive(Action)]
#[viewer("传送到所选楼层的固定落脚点")]
pub struct UseTeleporter;

impl Action<Teleport> for UseTeleporter {
    type Params = (
        Destinations<'static, 'static>,
        ResMut<'static, PendingTravel>,
        Single<'static, 'static, &'static mut HeroControl, With<Hero>>,
    );
    fn execute(
        &self,
        event: &Teleport,
        (choices, mut pending, mut control): SystemParamItem<Self::Params>,
    ) -> Result {
        if **control == HeroControl::Travel && pending.0.is_none() {
            if choices.contains(event.0) {
                pending.0 = Some(TravelTarget::Floor(event.0));
            } else {
                **control = HeroControl::Free;
            }
        }
        Ok(())
    }
}
