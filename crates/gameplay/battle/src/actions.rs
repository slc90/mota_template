use crate::{Combatant, Outcome, resolve};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_attributes::{Attack, Defense, Experience, Gold, Health, Shield};
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_event::{Action, Emission};
use mota_interaction::{
    FinishInteraction, FloorObjects, Interact, InteractionOutcome, StepInteractions, StepTarget,
};
use mota_monsters::{Monster, Reward};

/// 结算勇士与怪物的战斗。
#[derive(Action)]
#[viewer("结算勇士与怪物的战斗")]
pub struct ResolveBattle;

impl Action<Interact> for ResolveBattle {
    type Params = (
        FloorObjects<'static, 'static>,
        Single<
            'static,
            'static,
            (
                &'static mut Health,
                &'static Attack,
                &'static Defense,
                &'static Shield,
                &'static mut HeroControl,
                Option<&'static mut StepInteractions>,
            ),
            With<Hero>,
        >,
        Query<
            'static,
            'static,
            (&'static mut Health, &'static Attack, &'static Defense),
            (With<Monster>, Without<Hero>),
        >,
        MessageWriter<'static, MonsterDefeated>,
        Commands<'static, 'static>,
    );

    fn execute(
        &self,
        msg: &Interact,
        (floor, hero, mut monsters, mut victories, mut commands): SystemParamItem<Self::Params>,
    ) -> Result {
        let Some(target) = floor.find(msg.0) else {
            return Ok(());
        };
        let (mut enemy_hp, &attack, &defense) = monsters.get_mut(target)?;
        let (mut hp, &hero_attack, &hero_defense, &shield, mut control, step) = hero.into_inner();
        if enemy_hp.0 == 0 || *control == HeroControl::Defeated {
            return Ok(());
        }
        let hero = Combatant {
            health: *hp,
            attack: hero_attack,
            defense: hero_defense,
        };
        let enemy = Combatant {
            health: *enemy_hp,
            attack,
            defense,
        };
        match resolve(hero, enemy, shield) {
            Outcome::Victory { hero_health } => {
                *hp = hero_health;
                enemy_hp.0 = 0;
                // 等击败事件发放奖励并移除怪物后，才允许下一步移动。
                if let Some(mut step) = step
                    && step.current == StepTarget::Contact(msg.0)
                {
                    step.current = StepTarget::Victory(msg.0);
                }
                victories.write(MonsterDefeated(msg.0));
            }
            Outcome::Defeat { monster_health } => {
                hp.0 = 0;
                *enemy_hp = monster_health;
                *control = HeroControl::Defeated;
            }
            Outcome::Stalemate => *control = HeroControl::Defeated,
        }
        commands.trigger(InteractionOutcome::Battle(msg.0));
        bevy::log::debug!(
            map_id = msg.0.map.0,
            ordinal = msg.0.ordinal,
            hero_hp = hp.0,
            monster_hp = enemy_hp.0,
            victory = enemy_hp.0 == 0,
            "战斗结算完成"
        );
        Ok(())
    }

    fn emits(&self) -> Vec<Emission> {
        vec![Emission::of::<MonsterDefeated>(None)]
    }
}

/// 发放战斗奖励。
#[derive(Action)]
#[viewer("发放战斗奖励")]
pub struct GrantReward;
impl Action<MonsterDefeated> for GrantReward {
    type Params = (
        Single<'static, 'static, (&'static mut Gold, &'static mut Experience), With<Hero>>,
        FloorObjects<'static, 'static>,
        Query<'static, 'static, &'static Reward, With<Monster>>,
    );
    fn execute(
        &self,
        msg: &MonsterDefeated,
        (hero, floor, rewards): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0)
            && let Ok(reward) = rewards.get(entity)
        {
            let (mut gold, mut experience) = hero.into_inner();
            gold.0 += reward.gold;
            experience.0 += reward.experience;
        }
        Ok(())
    }
}

/// 移除怪物。
#[derive(Action)]
#[viewer("移除怪物")]
pub struct RemoveMonster;
impl Action<MonsterDefeated> for RemoveMonster {
    type Params = (Commands<'static, 'static>, FloorObjects<'static, 'static>);
    fn execute(
        &self,
        msg: &MonsterDefeated,
        (mut commands, floor): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0) {
            commands.entity(entity).despawn();
        }
        Ok(())
    }
}

impl Action<MonsterDefeated> for FinishInteraction {
    type Params = Query<'static, 'static, &'static mut StepInteractions, With<Hero>>;
    fn execute(&self, msg: &MonsterDefeated, mut hero: SystemParamItem<Self::Params>) -> Result {
        if let Ok(mut step) = hero.single_mut()
            && step.current == StepTarget::Victory(msg.0)
        {
            step.current = StepTarget::Done;
        }
        Ok(())
    }
}

mota_interaction::message!(MonsterDefeated, "战斗结束，来源为被击败的怪物。");
