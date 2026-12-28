use super::ordinary::FloorObjects;
use crate::{HeroControl, Interact, MonsterDefeated, StepInteractions, StepTarget};
use bevy::{ecs::system::SystemParamItem, prelude::*};
use mota_event::{Action, Emission};
use mota_project_battle::{Combatant, Outcome, resolve};
use mota_project_database::{
    attributes::{Attack, Defense, Health, Shield},
    characters::Hero,
    monsters::Monster,
};

#[derive(Action)]
#[viewer("结算勇士与怪物的战斗")]
pub(crate) struct ResolveBattle;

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
    );

    fn execute(
        &self,
        msg: &Interact,
        (floor, hero, mut monsters, mut victories): SystemParamItem<Self::Params>,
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
