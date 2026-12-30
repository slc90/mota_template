use bevy::prelude::*;
use mota_attributes::Health;
use mota_monsters::{MonsterForm, MonsterInfo};
use mota_object::Passage;

/// 变身沿类型定义逐次推进。重生期间保留实例句柄和再次出现时的生命。
#[derive(Component, Default, Clone, Copy, Reflect, serde::Serialize, serde::Deserialize)]
#[reflect(Component)]
pub struct MonsterProgress {
    forms: u32,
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
    /// 从初始定义恢复当前形态，再由快照写回实际生命和攻防。
    pub fn restore(self, mut entity: EntityWorldMut) -> Result {
        for _ in 0..self.forms {
            next(&entity)
                .ok_or("找不到存档中的变身目标")?
                .apply(&mut entity);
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
