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

/// 只从在场怪物与伸出的地刺收集伤害来源。预览时额外排除未探测到的怪物。
#[derive(Clone, Copy)]
pub struct HazardSource<'w> {
    object: EntityRef<'w>,
    at: IVec2,
    kind: DatabaseType,
    attack: Attack<'w>,
}

#[derive(Clone, Copy)]
enum Attack<'w> {
    Monster(&'w MonsterInfo),
    Spikes(u32),
}

impl<'w> HazardSource<'w> {
    /// 读取实际在场的危险来源。暂停重生的怪物没有通行组件。
    pub fn read(object: EntityRef<'w>) -> Option<Self> {
        let (at, attack) = if let Some(info) = object.get::<MonsterInfo>() {
            object.get::<Passage>()?;
            (center(object), Attack::Monster(info))
        } else {
            let mota_terrains::Mechanism::Spikes(amount) =
                *object.get::<mota_terrains::Mechanism>()?
            else {
                return None;
            };
            if !object.components::<&mota_terrains::Active>().0 {
                return None;
            }
            (
                position(object.components::<&GridPosition>()),
                Attack::Spikes(amount),
            )
        };
        Some(Self {
            object,
            at,
            kind: *object.components::<&DatabaseType>(),
            attack,
        })
    }

    /// 地刺始终可见，潜伏怪物只在被探测到时参加预览。
    pub(super) fn known(&self, hero: EntityRef) -> bool {
        matches!(self.attack, Attack::Spikes(_)) || visible(hero, self.object)
    }
}

/// 落脚时先确定所有来源，避免一只怪物后退改变同一步的夹击判定。
#[derive(Component)]
pub struct Hazards {
    source: InstanceHandle,
    effects: Vec<(Entity, IVec2, &'static dyn StepEffect)>,
    spikes: Option<(Entity, u64)>,
}

/// 一步中实际造成伤害的攻击。多个怪物合并通知，地刺只在轮到它结算时通知。
#[derive(Event, Clone, Copy)]
pub enum HazardHit {
    /// 领域、夹击或阻击命中的勇士。
    Monster(Entity),
    /// 刺伤勇士的地刺。
    Spikes(Entity),
}

#[derive(Default)]
struct Outcome {
    monster_damage: u64,
    spikes: Option<(Entity, u64)>,
    retreats: Vec<(Entity, IVec2)>,
}

impl Outcome {
    fn damage(&self) -> u64 {
        self.monster_damage + self.spikes.map_or(0, |(_, amount)| amount)
    }
}

impl Hazards {
    /// 用首个触发对象标识整步撤回记录。
    pub fn source(&self) -> InstanceHandle {
        self.source
    }

    /// 按落脚格收集攻击，夹击双方必须同时在来源列表内。
    pub fn at(cell: &GridPosition, sources: &[HazardSource]) -> Option<Self> {
        let here = position(cell);
        let mut effects = Vec::new();
        let mut source = None;
        let mut spikes = None;
        for enemy in sources {
            let delta = enemy.at - here;
            match enemy.attack {
                Attack::Spikes(amount) if delta == IVec2::ZERO => {
                    spikes.get_or_insert((enemy.object.id(), 0)).1 += u64::from(amount);
                    source.get_or_insert(*enemy.object.components::<&InstanceHandle>());
                }
                Attack::Spikes(_) => {}
                Attack::Monster(info) => {
                    let nearby = Nearby {
                        offset: delta,
                        opposite: &|| {
                            sources
                                .iter()
                                .any(|other| other.kind == enemy.kind && other.at == here - delta)
                        },
                    };
                    for special in info.specials {
                        if let Some(effect) = special.on_step(&nearby) {
                            source.get_or_insert(*enemy.object.components::<&InstanceHandle>());
                            effects.push((enemy.object.id(), delta, effect));
                        }
                    }
                }
            }
        }
        let source = source?;
        effects.sort_by_key(|(_, delta, effect)| effect.order(*delta));
        Some(Self {
            source,
            effects,
            spikes,
        })
    }

    fn resolve(&self, world: &World, mut stats: HeroStats) -> Outcome {
        let mut result = Outcome::default();
        for &(id, delta, effect) in &self.effects {
            let amount =
                effect.loss(
                    stats.health,
                    &|| match Battle::from_entity(stats, world.entity(id)).loss() {
                        Loss::Finite(n) => Some(n),
                        Loss::Infinite => None,
                    },
                );
            result.monster_damage += u64::from(amount);
            stats.health = stats.health.saturating_sub(amount);
            if stats.health == 0 {
                return result;
            }
            if effect.retreat() {
                result.retreats.push((id, delta));
            }
        }
        result.spikes = self.spikes.filter(|&(_, amount)| amount > 0);
        result
    }

    /// 只计算伤害，不改变生命或怪物位置。
    pub(super) fn damage(&self, world: &World, stats: HeroStats) -> u64 {
        self.resolve(world, stats).damage()
    }

    /// 在撤回记录采集之后、拾取等落脚交互之前结算。
    pub fn apply(world: &mut World) -> Result {
        let hero = world.query_filtered::<Entity, With<Hero>>().single(world)?;
        let hazards = world
            .entity_mut(hero)
            .take::<Self>()
            .ok_or("缺少落脚伤害")?;
        let stats = HeroStats::read(world.entity(hero));
        let result = hazards.resolve(world, stats);
        let damage = result.damage();
        let mut moved = false;
        for (id, delta) in result.retreats {
            moved |= retreat(world, id, delta);
        }
        let mut actor = world.entity_mut(hero);
        let health = u64::from(stats.health).saturating_sub(damage) as u32;
        actor.insert(Health(health));
        if health == 0 {
            actor.insert(HeroControl::Defeated);
        }
        actor
            .get_mut::<StepInteractions>()
            .ok_or("落脚交互已结束")?
            .current = StepTarget::Done;
        if result.monster_damage > 0 {
            world.trigger(HazardHit::Monster(hero));
        }
        if let Some((trap, _)) = result.spikes {
            world.trigger(HazardHit::Spikes(trap));
        }
        if moved || damage != 0 {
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
        if other == id
            || (world.get::<Passage>(other).is_none()
                && !world.entity(other).contains::<mota_characters::Joined>())
        {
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
