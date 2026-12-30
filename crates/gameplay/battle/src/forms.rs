use bevy::prelude::*;
use mota_attributes::Health;
use mota_monsters::{FollowingPhases, MonsterForm, MonsterInfo, MonsterPhase};
use mota_object::Passage;

/// 记录单只怪物的形态、已通过的阶段数和重生生命。
#[derive(Component, Default, Clone, Copy, Reflect, serde::Serialize, serde::Deserialize)]
#[reflect(Component)]
pub struct MonsterProgress {
    forms: u32,
    cleared: usize,
    pub(crate) revive: Option<u32>,
}

fn next(entity: &EntityWorldMut) -> Option<&'static dyn MonsterForm> {
    entity.get::<MonsterInfo>()?.defeat().form
}

pub(super) fn defeated(mut entity: EntityWorldMut) {
    let mut progress = entity.get::<MonsterProgress>().copied().unwrap_or_default();
    if progress.revive.is_some() {
        entity.remove::<Passage>();
    } else if let Some(form) = next(&entity) {
        form.apply(&mut entity);
        progress.forms += 1;
        entity.insert(progress);
    } else {
        entity.despawn();
    }
}

impl MonsterProgress {
    /// 当前形态已经通过的阶段数，供血条和阶段事件读取。
    pub fn cleared(self) -> usize {
        self.cleared
    }

    pub(super) fn next_phase(self, monster: EntityRef) -> Option<MonsterPhase> {
        monster
            .get::<FollowingPhases>()?
            .0
            .get(self.cleared)
            .copied()
    }

    pub(super) fn advance(mut self, mut entity: EntityWorldMut) -> Result {
        let phase = self
            .next_phase(entity.as_readonly())
            .ok_or("找不到下一战斗阶段")?;
        self.cleared += 1;
        phase.apply(&mut entity);
        entity.insert(self);
        Ok(())
    }

    /// 从初始定义恢复当前形态，再由快照写回实际生命和攻防。
    pub fn restore(self, mut entity: EntityWorldMut) -> Result {
        for _ in 0..self.forms {
            next(&entity)
                .ok_or("找不到存档中的变身目标")?
                .apply(&mut entity);
        }
        if let Some(index) = self.cleared.checked_sub(1) {
            let phase = entity
                .get::<FollowingPhases>()
                .and_then(|list| list.0.get(index))
                .copied()
                .ok_or("找不到存档中的战斗阶段")?;
            phase.apply(&mut entity);
        }
        if self.revive.is_some() {
            entity.remove::<Passage>();
        }
        Ok(())
    }
}

/// 只在跨层到达时恢复目标楼层等待重生的怪物。
pub fn revive(world: &mut World, root: Entity) {
    let mut query = world.query::<(&ChildOf, &mut MonsterProgress, Entity)>();
    let ready: Vec<_> = query
        .iter_mut(world)
        .filter_map(|(parent, mut progress, id)| {
            if parent.parent() != root || progress.revive.is_none() {
                return None;
            }
            Some((id, progress.revive.take()?))
        })
        .collect();
    for (id, hp) in ready {
        world.entity_mut(id).insert((Health(hp), Passage::OnBump));
    }
}
