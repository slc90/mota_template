use crate::{Battle, HATRED_PER_KILL, Hatred, HeroStats, MonsterProgress};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_ailments::{Curse, Poison, Slowness, Weakness};
use mota_attributes::{Attack, Defense, Experience, Gold, Health};
use mota_characters::Hero;
use mota_control::HeroControl;
use mota_event::{Action, Emission};
use mota_interaction::{
    FloorObjects, Interact, InteractionOutcome, Sourced, StepInteractions, StepTarget,
};
use mota_monsters::{Monster, MonsterInfo, Reward, special::Victory};
use std::num::NonZeroU32;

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
            EntityRef<'static>,
            (With<Hero>, Without<bevy::ecs::resource::IsResource>),
        >,
        Query<
            'static,
            'static,
            EntityRef<'static>,
            (With<Monster>, Without<bevy::ecs::resource::IsResource>),
        >,
        MessageWriter<'static, MonsterDefeated>,
        MessageWriter<'static, PhaseCleared>,
        Commands<'static, 'static>,
    );

    fn execute(
        &self,
        msg: &Interact,
        (floor, hero, monsters, mut victories, mut phases, mut commands): SystemParamItem<
            Self::Params,
        >,
    ) -> Result {
        let Some(target) = floor.find(msg.0) else {
            return Ok(());
        };
        let monster = monsters.get(target)?;
        let health = monster.components::<&Health>().0;
        if health == 0 || hero.get::<HeroControl>() == Some(&HeroControl::Defeated) {
            return Ok(());
        }
        let result = Battle::from_entity(HeroStats::read(*hero), monster).resolve();
        commands.entity(target).insert(result.monster);
        commands.entity(hero.id()).insert(result.hero);
        if result.monster.0 == 0 {
            let source = msg.0;
            commands
                .entity(hero.id())
                .queue(move |mut entity: EntityWorldMut| {
                    if let Some(mut step) = entity.get_mut::<StepInteractions>()
                        && step.current == StepTarget::Contact(source)
                    {
                        step.current = StepTarget::Victory(source);
                    }
                });
            let mut progress = monster
                .get::<MonsterProgress>()
                .copied()
                .unwrap_or_default();
            if progress.next_phase(monster).is_some() {
                phases.write(PhaseCleared(source));
            } else {
                if monster
                    .get::<MonsterInfo>()
                    .is_some_and(|info| info.defeat().respawn)
                {
                    progress.revive = Some(health);
                    commands.entity(target).insert(progress);
                }
                victories.write(MonsterDefeated(source));
            }
        } else {
            commands.entity(hero.id()).insert(HeroControl::Defeated);
        }
        commands.trigger(InteractionOutcome::Battle(msg.0));
        bevy::log::debug!(
            map_id = msg.0.map.0,
            ordinal = msg.0.ordinal,
            hero_hp = result.hero.0,
            monster_hp = result.monster.0,
            victory = result.monster.0 == 0,
            "战斗结算完成"
        );
        Ok(())
    }

    fn emits(&self) -> Vec<Emission> {
        vec![
            Emission::of::<PhaseCleared>(None),
            Emission::of::<MonsterDefeated>(None),
        ]
    }
}

trait WonBattle: Sourced {
    const FINAL: bool;
}
impl WonBattle for PhaseCleared {
    const FINAL: bool = false;
}
impl WonBattle for MonsterDefeated {
    const FINAL: bool = true;
}

/// 按战前的诅咒状态结算最终奖励，每次胜利都应用当前阶段的效果。
#[derive(Action)]
#[viewer("击败整只怪物时发奖，随后结算本场战后效果")]
pub struct ApplyVictory;
impl<M: WonBattle> Action<M> for ApplyVictory {
    type Params = (
        Single<
            'static,
            'static,
            (
                Entity,
                &'static mut Gold,
                &'static mut Experience,
                &'static mut Attack,
                &'static mut Defense,
                Option<&'static Hatred>,
                Option<&'static Poison>,
                Option<&'static Weakness>,
                Option<&'static Slowness>,
                Has<Curse>,
            ),
            With<Hero>,
        >,
        FloorObjects<'static, 'static>,
        Query<'static, 'static, (&'static Reward, Option<&'static MonsterInfo>), With<Monster>>,
        Commands<'static, 'static>,
    );
    fn execute(
        &self,
        msg: &M,
        (hero, floor, rewards, mut commands): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.source()) {
            let (reward, info) = rewards.get(entity)?;
            let (
                id,
                mut gold,
                mut experience,
                mut attack,
                mut defense,
                hatred,
                poison,
                weakness,
                slow,
                cursed,
            ) = hero.into_inner();
            if M::FINAL && !cursed {
                gold.0 += reward.gold;
                experience.0 += reward.experience;
            }
            let mut hero = commands.entity(id);
            let mut changes = Victory {
                hatred: hatred.map_or(0, |h| h.0),
                ..default()
            };
            for special in info.map_or(&[][..], |i| i.specials) {
                special.victory(&mut changes);
            }
            if let Some(n) = added(poison.map(|v| v.0), changes.poison) {
                hero.insert(Poison(n));
            }
            if let Some(n) = added(weakness.map(|v| v.0), changes.weakness) {
                hero.insert(Weakness(n));
            }
            if let Some(n) = added(slow.map(|v| v.0), changes.slow) {
                hero.insert(Slowness(n));
            }
            if changes.curse {
                hero.insert(Curse);
            }
            if changes.attack_loss != 0 {
                attack.0 = attack.0.saturating_sub(changes.attack_loss);
            }
            if changes.defense_loss != 0 {
                defense.0 = defense.0.saturating_sub(changes.defense_loss);
            }
            if M::FINAL {
                changes.hatred += HATRED_PER_KILL;
            }
            hero.insert(Hatred(changes.hatred));
        }
        Ok(())
    }
}

fn added(previous: Option<NonZeroU32>, layers: u32) -> Option<NonZeroU32> {
    NonZeroU32::new(layers).map(|n| n.saturating_add(previous.map_or(0, NonZeroU32::get)))
}

/// 处理重生、变身或永久移除时的道具掉落。
#[derive(Action)]
#[viewer("重生怪物暂时消失，变身怪物改变形态，其余怪物消失并在战斗格留下指定道具")]
pub struct RemoveMonster;
impl Action<MonsterDefeated> for RemoveMonster {
    type Params = (Commands<'static, 'static>, FloorObjects<'static, 'static>);
    fn execute(
        &self,
        msg: &MonsterDefeated,
        (mut commands, floor): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0) {
            commands.entity(entity).queue(crate::forms::defeated);
        }
        Ok(())
    }
}

/// 当前阶段的效果结算完毕后再切换属性和外观。
#[derive(Action)]
#[viewer("怪物以满生命进入下一阶段")]
pub struct AdvancePhase;
impl Action<PhaseCleared> for AdvancePhase {
    type Params = (Commands<'static, 'static>, FloorObjects<'static, 'static>);
    fn execute(
        &self,
        msg: &PhaseCleared,
        (mut commands, floor): SystemParamItem<Self::Params>,
    ) -> Result {
        if let Some(entity) = floor.find(msg.0) {
            commands.entity(entity).queue(|entity: EntityWorldMut| {
                entity
                    .get::<MonsterProgress>()
                    .copied()
                    .unwrap_or_default()
                    .advance(entity)
            });
        }
        Ok(())
    }
}

/// 阶段胜利与最终胜利都结束本次接触。
#[derive(Action)]
#[viewer("完成本次战斗")]
pub struct FinishBattle;
impl<M: WonBattle> Action<M> for FinishBattle {
    type Params = Query<'static, 'static, &'static mut StepInteractions, With<Hero>>;
    fn execute(&self, msg: &M, mut hero: SystemParamItem<Self::Params>) -> Result {
        if let Ok(mut step) = hero.single_mut()
            && step.current == StepTarget::Victory(msg.source())
        {
            step.current = StepTarget::Done;
        }
        Ok(())
    }
}

mota_interaction::message!(PhaseCleared, "通过当前阶段，怪物仍在场。");
mota_interaction::message!(MonsterDefeated, "战斗结束，来源为被击败的怪物。");
