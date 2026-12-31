use crate::MonsterDefeated;
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_ailments::Curse;
use mota_attributes::{Attack, Defense, Experience, Gold, Health, Level, Shield};
use mota_characters::CharacterDefinition;
use mota_characters::Hero;
use mota_event::Action;
use mota_interaction::FloorObjects;
use mota_inventory::{Inventory, Treasure};
use mota_monsters::{Monster, Reward};

/// 在本场战后效果生效前发放整只怪物的奖励。
#[derive(Action)]
#[viewer(
    "勇士未受诅咒时获得金币和经验，持有幸运金币时金币翻倍。累计经验足够时自动升级并领取每一级的奖励"
)]
pub struct GrantRewards;

impl Action<MonsterDefeated> for GrantRewards {
    type Params = (
        Single<
            'static,
            'static,
            (
                &'static mut Gold,
                &'static mut Experience,
                &'static mut Level,
                &'static mut Health,
                &'static mut Attack,
                &'static mut Defense,
                &'static mut Shield,
                Has<Curse>,
                &'static Inventory,
                &'static CharacterDefinition,
            ),
            With<Hero>,
        >,
        FloorObjects<'static, 'static>,
        Query<'static, 'static, &'static Reward, With<Monster>>,
    );

    fn execute(
        &self,
        msg: &MonsterDefeated,
        (hero, floor, rewards): SystemParamItem<Self::Params>,
    ) -> Result {
        let (
            mut gold,
            mut experience,
            mut level,
            mut health,
            mut attack,
            mut defense,
            mut shield,
            cursed,
            inventory,
            definition,
        ) = hero.into_inner();
        if cursed {
            return Ok(());
        }
        let Some(entity) = floor.find(msg.0) else {
            return Ok(());
        };
        let reward = rewards.get(entity)?;
        let multiplier = if inventory.treasures.contains_key(&Treasure::LuckyCoin) {
            2
        } else {
            1
        };
        gold.0 += reward.gold * multiplier;
        if reward.experience == 0 {
            return Ok(());
        }
        experience.0 += reward.experience;
        let earned = level.0 - definition.level.0;
        for (target, gain) in definition.progression().skip(earned as usize) {
            if experience.0 < gain.required.0 {
                break;
            }
            *level = target;
            health.0 += gain.health.0;
            attack.0 += gain.attack.0;
            defense.0 += gain.defense.0;
            shield.0 += gain.shield.0;
            tracing::debug!(level = level.0, experience = experience.0, "勇士升级");
        }
        Ok(())
    }
}
