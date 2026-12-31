use crate::{Battle, HeroStats, Loss};
use bevy::prelude::*;
use mota_attributes::Health;
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_grid::{GridPosition, GridSize, MapSize};
use mota_interaction::{InteractionOutcome, StepInteractions, StepTarget};
use mota_inventory::{Inventory, Treasure};
use mota_map_index::{CurrentMap, InstanceHandle};
use mota_monsters::{
    Monster, MonsterInfo,
    special::{Nearby, StepEffect},
};
use mota_object::{DatabaseType, Passage};

fn position(cell: &GridPosition) -> IVec2 {
    IVec2::new(cell.x as i32, cell.y as i32)
}

fn center(enemy: EntityRef) -> IVec2 {
    position(enemy.components::<&GridPosition>())
        + enemy.components::<&Monster>().battle_cell.as_ivec2()
}

/// 潜伏只影响地图显示，探测范围按战斗格周围的正方形计算。
pub fn visible(hero: EntityRef, enemy: EntityRef) -> bool {
    if enemy.components::<&Health>().0 == 0 {
        return false;
    }
    let Some(info) = enemy.get::<MonsterInfo>() else {
        return true;
    };
    let detector = (hero.get::<ChildOf>() == enemy.get::<ChildOf>()
        && hero
            .get::<Inventory>()
            .is_some_and(|bag| bag.treasures.contains_key(&Treasure::Detector)))
    .then(|| center(enemy) - position(hero.components::<&GridPosition>()));
    info.specials
        .iter()
        .all(|special| special.visible(detector))
}

/// 落脚判定只读取在场怪物的位置、类型和属性。
pub type HazardSource<'a> = (
    Entity,
    &'a InstanceHandle,
    &'a DatabaseType,
    &'a GridPosition,
    &'a Monster,
    &'a MonsterInfo,
);

/// 落脚时先确定所有来源，避免一只怪物后退改变同一步的夹击判定。
#[derive(Component)]
pub struct Hazards {
    source: InstanceHandle,
    effects: Vec<(Entity, IVec2, &'static dyn StepEffect)>,
}

impl Hazards {
    /// 第一个触发的怪物标识，用于将整步合并到同一条撤回记录。
    pub fn source(&self) -> InstanceHandle {
        self.source
    }

    /// 只在走完一步时检查当前楼层。
    pub fn at<'a>(
        cell: &GridPosition,
        enemies: impl Iterator<Item = HazardSource<'a>> + Clone,
    ) -> Option<Self> {
        let here = position(cell);
        let mut effects = Vec::new();
        let mut source = None;
        for (entity, handle, kind, at, monster, info) in enemies.clone() {
            let delta = position(at) + monster.battle_cell.as_ivec2() - here;
            let nearby = Nearby {
                offset: delta,
                opposite: &|| {
                    enemies.clone().any(|(_, _, other, at, m, _)| {
                        other == kind && position(at) + m.battle_cell.as_ivec2() == here - delta
                    })
                },
            };
            for special in info.specials {
                if let Some(effect) = special.on_step(&nearby) {
                    source.get_or_insert(*handle);
                    effects.push((entity, delta, effect));
                }
            }
        }
        Some(Self {
            source: source?,
            effects,
        })
    }

    /// 在撤回记录采集之后、拾取等落脚交互之前结算。
    pub fn apply(world: &mut World) -> Result {
        let hero = world.query_filtered::<Entity, With<Hero>>().single(world)?;
        let hazards = world
            .entity_mut(hero)
            .take::<Self>()
            .ok_or("缺少落脚时触发的怪物属性")?;
        let mut stats = HeroStats::read(world.entity(hero));
        let before = stats.health;
        let mut moved = false;
        for (id, delta, effect) in hazards.effects {
            let amount =
                effect.loss(
                    stats.health,
                    &|| match Battle::from_entity(stats, world.entity(id)).loss() {
                        Loss::Finite(n) => Some(n),
                        Loss::Infinite => None,
                    },
                );
            stats.health = stats.health.saturating_sub(amount);
            if stats.health == 0 {
                break;
            }
            if effect.retreat() {
                moved |= retreat(world, id, delta);
            }
        }
        let mut hero = world.entity_mut(hero);
        hero.insert(Health(stats.health));
        if stats.health == 0 {
            hero.insert(HeroControl::Defeated);
        }
        hero.get_mut::<StepInteractions>()
            .ok_or("落脚交互已结束")?
            .current = StepTarget::Done;
        if moved || before != stats.health {
            world.trigger(InteractionOutcome::Hazard(hazards.source));
        }
        Ok(())
    }
}

fn retreat(world: &mut World, id: Entity, delta: IVec2) -> bool {
    let root = world.resource::<CurrentMap>().0;
    let map = world.entity(root).components::<&MapSize>();
    let to = position(world.entity(id).components::<&GridPosition>()) + delta;
    let size = world.entity(id).components::<&GridSize>();
    if to.min_element() < 0
        || to.x as u32 + size.width > map.width
        || to.y as u32 + size.height > map.height
    {
        return false;
    }
    for other in world.entity(root).components::<&Children>().iter() {
        if other == id || world.get::<Passage>(other).is_none() {
            continue;
        }
        let at = position(world.entity(other).components::<&GridPosition>());
        let area = world.entity(other).components::<&GridSize>();
        if to.x < at.x + area.width as i32
            && at.x < to.x + size.width as i32
            && to.y < at.y + area.height as i32
            && at.y < to.y + size.height as i32
        {
            return false;
        }
    }
    world.entity_mut(id).insert(GridPosition {
        x: to.x as u32,
        y: to.y as u32,
    });
    true
}
