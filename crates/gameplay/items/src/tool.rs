use bevy::prelude::*;
use mota_characters::{Facing, Joined, PARTY_MODE, PartyMode};
use mota_doors::{ConvertedDoor, DoorOpened};
use mota_grid::{GridPosition, GridSize, MapSize};
use mota_inventory::{Inventory, Treasure};
use mota_items::Tool;
use mota_map_index::{InstanceHandle, MapId};
use mota_maps::roles::StairLanding;
use mota_monsters::{Boss, Monster, MonsterInfo};
use mota_object::Passage;
use mota_terrains::{Obstacle, YellowDoor};

/// 物品栏暂停期间已确定的一次使用。确认时直接执行选中时取得的目标。
pub struct ToolUse {
    hero: Entity,
    kind: Tool,
    remaining: u32,
    action: Action,
}

enum Action {
    Remove(Vec<Entity>),
    Open(Vec<Entity>),
    Convert(Entity),
    Transform(Entity),
    Travel(MapId, GridPosition),
}

impl ToolUse {
    /// 只读检查背包和当前楼层。无法使用时给出物品详情中的提示。
    pub fn prepare(world: &World, hero: Entity, kind: Tool) -> Result<Self, &'static str> {
        let (bag, parent, position, facing) =
            world
                .entity(hero)
                .components::<(&Inventory, &ChildOf, &GridPosition, &Facing)>();
        let count = bag.tools.get(&kind).ok_or("没有这件道具")?;
        let floor = world.entity(parent.parent());
        let (children, size, map) = floor.components::<(&Children, &MapSize, &MapId)>();
        let objects = || children.iter().map(|id| world.entity(id));
        let at = |cell: &GridPosition| {
            let cell = cell.clone();
            objects().filter(move |obj| {
                obj.get::<GridPosition>()
                    .is_some_and(|origin| obj.components::<&GridSize>().contains(origin, &cell))
            })
        };
        let adjacent = |direction: Facing| {
            let delta = direction.offset();
            Some(GridPosition {
                x: position.x.checked_add_signed(delta.x)?,
                y: position.y.checked_add_signed(delta.y)?,
            })
        };
        let front = adjacent(*facing);
        let obstacle = |kind| {
            front
                .as_ref()
                .and_then(|cell| at(cell).find(|obj| obj.get::<Obstacle>() == Some(&kind)))
                .map(|obj| obj.id())
        };
        let monster = |cell: &GridPosition| {
            let target = at(cell)
                .find(|obj| obj.contains::<Monster>() && obj.contains::<Passage>())
                .ok_or("面前没有怪物")?;
            if target.contains::<Boss>() {
                return Err("这件道具对首领无效");
            }
            if !bag.treasures.contains_key(&Treasure::HolyCross)
                && target
                    .get::<MonsterInfo>()
                    .is_some_and(|info| info.specials.iter().any(|s| s.requires_cross()))
            {
                return Err("怪物无敌，需要持有圣十字架");
            }
            Ok(target.id())
        };
        let action = match kind {
            Tool::Pickaxe => Action::Remove(vec![
                obstacle(Obstacle::Stone).ok_or("面前没有可以破坏的墙")?,
            ]),
            Tool::IcePick => Action::Remove(vec![
                obstacle(Obstacle::Ice).ok_or("面前没有可以破坏的冰墙")?,
            ]),
            Tool::FrostBadge => Action::Remove(vec![
                obstacle(Obstacle::Lava).ok_or("面前没有可以清除的熔岩")?,
            ]),
            Tool::DoorWand => Action::Convert(
                obstacle(Obstacle::Convertible).ok_or("面前没有可以变成黄门的障碍")?,
            ),
            Tool::Earthquake => Action::Remove(
                objects()
                    .filter(|obj| obj.get::<Obstacle>() == Some(&Obstacle::Stone))
                    .map(|obj| obj.id())
                    .collect(),
            ),
            Tool::MasterKey => Action::Open(
                objects()
                    .filter(|obj| obj.contains::<YellowDoor>())
                    .map(|obj| obj.id())
                    .collect(),
            ),
            Tool::Bomb | Tool::DivineSword => {
                let target = monster(front.as_ref().ok_or("面前没有怪物")?)?;
                if kind == Tool::Bomb {
                    Action::Remove(vec![target])
                } else {
                    Action::Transform(target)
                }
            }
            Tool::HolyHammer => {
                let mut targets = Vec::new();
                for cell in [Facing::Up, Facing::Down, Facing::Left, Facing::Right]
                    .into_iter()
                    .filter_map(adjacent)
                {
                    if let Ok(target) = monster(&cell)
                        && !targets.contains(&target)
                    {
                        targets.push(target);
                    }
                }
                if targets.is_empty() {
                    return Err("上下左右没有可以消灭的怪物");
                }
                Action::Remove(targets)
            }
            Tool::SymmetryFlyer => {
                let landing = GridPosition {
                    x: size.width - 1 - position.x,
                    y: size.height - 1 - position.y,
                };
                if at(&landing).any(|obj| {
                    obj.contains::<Passage>()
                        || (obj.id() != hero
                            && obj.contains::<Joined>()
                            && matches!(PARTY_MODE, PartyMode::Independent { .. }))
                }) {
                    return Err("中心对称的位置不是可通行的空地");
                }
                Action::Travel(*map, landing)
            }
            Tool::Ascender | Tool::Descender => {
                let direction = if kind == Tool::Ascender {
                    StairLanding::FromBelow
                } else {
                    StairLanding::FromAbove
                };
                let (map, landing) = mota_travel::adjacent_landing(world, floor.id(), direction)?;
                Action::Travel(map, landing)
            }
        };
        Ok(Self {
            hero,
            kind,
            remaining: count - 1,
            action,
        })
    }

    /// 发起使用的勇士。
    pub fn hero(&self) -> Entity {
        self.hero
    }

    /// 录像中的道具种类。
    pub fn kind(&self) -> Tool {
        self.kind
    }

    /// 改变地图或勇士位置，并从共用背包扣除一份。
    pub fn apply(self, world: &mut World) -> Result {
        match self.action {
            Action::Remove(targets) => {
                for target in targets {
                    world.despawn(target);
                }
            }
            Action::Open(doors) => {
                for target in doors {
                    let id = *world.entity(target).components::<&InstanceHandle>();
                    world.despawn(target);
                    world.write_message(DoorOpened(id));
                }
            }
            Action::Transform(target) => {
                mota_battle::MonsterProgress::turn_into_slime(world.entity_mut(target))
            }
            Action::Convert(target) => ConvertedDoor::apply(world.entity_mut(target)),
            Action::Travel(map, pos) => mota_travel::place_hero(world, map, pos)?,
        }
        let mut bag = world
            .get_mut::<Inventory>(self.hero)
            .ok_or("勇士缺少背包")?;
        if self.remaining == 0 {
            bag.tools.remove(&self.kind);
        } else {
            bag.tools.insert(self.kind, self.remaining);
        }
        bevy::log::debug!(tool=?self.kind,"勇士使用道具");
        Ok(())
    }
}
