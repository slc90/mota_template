use bevy::prelude::*;
use mota_ailments::{Weakness, damage_percent, effective, extra_rounds};
use mota_attributes::{Attack, Defense, Health, Shield};
use mota_inventory::Inventory;
use mota_monsters::special::{Combat, Hits, Opponent, SpecialAttribute};
use mota_monsters::{MonsterInfo, Reward};
use std::fmt;

pub(crate) fn battle_reward(reward: &Reward, cursed: bool) -> Reward {
    if cursed {
        Reward::default()
    } else {
        reward.clone()
    }
}

/// 每次击败怪物增加的仇恨值。
pub const HATRED_PER_KILL: u32 = 1;

/// 勇士积累的仇恨。
#[derive(Component, Clone, Copy, Default, Reflect, serde::Serialize, serde::Deserialize)]
#[reflect(Component)]
pub struct Hatred(pub u32);

/// 勇士本场战斗使用的实际属性。
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct HeroStats {
    /// 当前生命。
    pub health: u32,
    attack: u32,
    defense: u32,
    shield: u32,
    damage_percent: u128,
    extra_rounds: u128,
    hatred: u32,
    cross: bool,
    cursed: bool,
}

impl HeroStats {
    /// 本场胜利时能获得的奖励。
    pub fn reward(&self, reward: &Reward) -> Reward {
        battle_reward(reward, self.cursed)
    }

    /// 实战、手册、地图和存档预览读取同一组战斗数据。
    pub fn read(hero: EntityRef) -> Self {
        let weakness = hero.get::<Weakness>();
        Self {
            health: hero.components::<&Health>().0,
            attack: effective(hero.components::<&Attack>().0, weakness),
            defense: effective(hero.components::<&Defense>().0, weakness),
            shield: hero.components::<&Shield>().0,
            damage_percent: damage_percent(hero.get()),
            extra_rounds: extra_rounds(hero.get()),
            hatred: hero.get::<Hatred>().map_or(0, |v| v.0),
            cursed: hero.contains::<mota_ailments::Curse>(),
            cross: hero.components::<&Inventory>().holy_cross,
        }
    }
}

/// 参与本次战斗的当前属性。
#[derive(Clone, Copy)]
pub struct Combatant {
    /// 剩余生命。
    pub health: Health,
    /// 本次攻击力。
    pub attack: Attack,
    /// 本次防御力。
    pub defense: Defense,
}

/// 击败怪物所需的生命损失，不以勇士当前生命为上限。
#[derive(Clone, Copy)]
pub enum Loss {
    /// 护盾抵扣后的损失，包含无伤获胜。
    Finite(u64),
    /// 勇士无法伤害怪物，包括双方都无法造成伤害的情况。
    Infinite,
}

impl fmt::Display for Loss {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Finite(value) => value.fmt(f),
            Self::Infinite => f.write_str("∞"),
        }
    }
}

/// 战斗的预计损失和单独提升攻防的收益。
pub struct Forecast {
    /// 当前属性下的预计生命损失。
    pub loss: Loss,
    /// 降低损失或首次破防所需的最小攻击增量。无伤时没有临界。
    pub critical: Option<u64>,
    /// 达到临界后少损失的生命。尚未破防或已经无伤时没有此项。
    pub attack_saving: Option<u64>,
    /// 防御增加一点后少损失的生命。尚未破防时没有此项。
    pub defense_saving: Option<u64>,
}

/// 一只怪物和一名勇士在当前状态下的交战。
pub struct Battle {
    hero: HeroStats,
    monster: Combatant,
    specials: &'static [&'static dyn SpecialAttribute],
}

pub(crate) struct ResultingHealth {
    pub hero: Health,
    pub monster: Health,
}

struct Calculation {
    loss: Loss,
    // 首次受到致命伤时的怪物生命。预估仍会继续推算到击败怪物。
    remaining: Option<u32>,
}

impl Battle {
    /// 从怪物当前属性和数据库定义准备战斗。
    pub fn new(hero: HeroStats, monster: Combatant, info: Option<&MonsterInfo>) -> Self {
        Self {
            hero,
            monster,
            specials: info.map_or(&[], |i| i.specials),
        }
    }

    /// 从地图对象读取战斗属性。
    pub fn from_entity(hero: HeroStats, enemy: EntityRef) -> Self {
        Self::new(
            hero,
            Combatant {
                health: *enemy.components::<&Health>(),
                attack: *enemy.components::<&Attack>(),
                defense: *enemy.components::<&Defense>(),
            },
            enemy.get(),
        )
    }

    fn modifiers(&self, hero: HeroStats, reactive_attack: u32) -> Combat {
        let opponent = Opponent {
            health: hero.health,
            attack: hero.attack,
            reactive_attack,
            defense: hero.defense,
            shield: hero.shield,
            hatred: hero.hatred,
            holy_cross: hero.cross,
        };
        let mut combat = Combat::default();
        for special in self.specials {
            special.combat(&opponent, &mut combat);
        }
        combat
    }

    fn stats(&self, combat: &Combat) -> Combatant {
        Combatant {
            health: self.monster.health,
            attack: Attack(combat.attack.unwrap_or(self.monster.attack.0)),
            defense: Defense(
                combat
                    .defense
                    .unwrap_or(self.monster.defense.0)
                    .max(combat.min_defense),
            ),
        }
    }

    /// 计入特殊属性后的怪物数值。
    pub fn stats_now(&self) -> Combatant {
        self.stats(&self.modifiers(self.hero, self.hero.attack))
    }

    /// 击败怪物预计损失的生命。
    pub fn loss(&self) -> Loss {
        self.calculate(self.hero).loss
    }

    pub(crate) fn resolve(&self) -> ResultingHealth {
        let result = self.calculate(self.hero);
        if let Loss::Finite(loss) = result.loss
            && loss < u64::from(self.hero.health)
        {
            return ResultingHealth {
                hero: Health(self.hero.health - loss as u32),
                monster: Health(0),
            };
        }
        ResultingHealth {
            hero: Health(if result.remaining.is_some() {
                0
            } else {
                self.hero.health
            }),
            monster: Health(result.remaining.unwrap_or(self.monster.health.0)),
        }
    }

    fn calculate(&self, hero: HeroStats) -> Calculation {
        self.evaluate(hero, hero.attack)
    }

    // 预测临界时可以暂时固定模仿和反击所依据的攻击，求下一次可能减伤的位置。
    fn evaluate(&self, hero: HeroStats, reactive_attack: u32) -> Calculation {
        let combat = self.modifiers(hero, reactive_attack);
        if combat.blocked {
            return Calculation {
                loss: Loss::Infinite,
                remaining: None,
            };
        }
        let enemy = self.stats(&combat);
        let mut hp = u128::from(enemy.health.0);
        let hit = u128::from(hero.attack.saturating_sub(enemy.defense.0));
        let defense = if combat.ignore_defense {
            0
        } else {
            hero.defense
        };
        let strike = u128::from(enemy.attack.0.saturating_sub(defense));
        let combo = strike * u128::from(combat.hits.unwrap_or(1));
        let counter = combat.per_attack;
        let scale = hero.damage_percent;
        let mut damage = Damage {
            shield: u128::from(hero.shield),
            scale,
            total: combat.direct,
            lethal: u128::from(hero.health),
            remaining: None,
        };
        damage.take(combat.opening, hp);
        let extra = combat.extra_rounds + hero.extra_rounds;
        let heal = |shield: u128, amount: u128| -> u128 {
            if amount <= shield {
                return 0;
            }
            let hits = Hits {
                strike,
                exposed: amount - shield,
                scale,
            };
            self.specials.iter().map(|s| s.recovery(&hits)).sum()
        };
        hp += heal(damage.shield, extra * combo);
        damage.take(extra * combo, hp);

        // 全部被护盾抵消的回合没有吸血，直接跳到盾破或最后一击。
        let per_round = counter + combo;
        if hit > 0 && per_round > 0 {
            let covered = (damage.shield / per_round).min((hp - 1) / hit);
            hp -= covered * hit;
            damage.take(covered * per_round, hp);
            if hp > hit && damage.shield > 0 {
                hp -= hit;
                damage.take(counter, hp);
                let healed = heal(damage.shield, combo);
                damage.take(combo, hp);
                hp += healed;
            }
        }
        // 盾破后每轮净削减量固定。无法压过吸血时也能立即结束推算。
        let healing = heal(0, combo);
        if hp > hit && hit <= healing {
            if per_round > 0 && damage.remaining.is_none() {
                damage.remaining = Some((hp - hit).min(u128::from(u32::MAX)) as u32);
            }
            return Calculation {
                loss: Loss::Infinite,
                remaining: damage.remaining,
            };
        }
        if hp > hit {
            let net = hit - healing;
            let rounds = (hp - hit).div_ceil(net);
            if per_round > 0 && damage.remaining.is_none() {
                let before_death = (damage.lethal * 100)
                    .div_ceil(damage.scale)
                    .saturating_sub(damage.total + 1)
                    / per_round;
                if before_death < rounds {
                    damage.remaining =
                        Some((hp - before_death * net - hit).min(u128::from(u32::MAX)) as u32);
                }
            }
            damage.take(rounds * per_round, hp);
            hp -= rounds * net;
        }
        // 勇士最后一次出手也触发反击。
        damage.take(counter, hp);
        let loss = damage.loss().max(combat.min_loss);
        Calculation {
            loss: Loss::Finite(loss.min(u128::from(u64::MAX)) as u64),
            remaining: damage.remaining,
        }
    }
}

struct Damage {
    shield: u128,
    scale: u128,
    total: u128,
    lethal: u128,
    remaining: Option<u32>,
}

impl Damage {
    fn loss(&self) -> u128 {
        self.total * self.scale / 100
    }
    fn take(&mut self, amount: u128, monster: u128) {
        self.total += amount.saturating_sub(self.shield);
        self.shield = self.shield.saturating_sub(amount);
        if self.remaining.is_none() && self.loss() >= self.lethal {
            self.remaining = Some(monster.min(u128::from(u32::MAX)) as u32);
        }
    }
}

impl Battle {
    /// 重新结算属性变化后的损失。反击和模仿会让损失随攻击上升而增加。
    pub fn forecast(&self) -> Forecast {
        let loss = self.loss();
        let mut result = Forecast {
            loss,
            critical: None,
            attack_saving: None,
            defense_saving: None,
        };
        match result.loss {
            Loss::Finite(n) => {
                let mut raised = self.hero;
                raised.defense = raised.defense.saturating_add(1);
                result.defense_saving = Some(match self.calculate(raised).loss {
                    Loss::Finite(after) => n.saturating_sub(after),
                    Loss::Infinite => 0,
                });
                if n == 0 {
                    return result;
                }
            }
            Loss::Infinite => {
                if self.modifiers(self.hero, self.hero.attack).blocked {
                    return result;
                }
            }
        }
        let improves = |loss| match (result.loss, loss) {
            (Loss::Infinite, Loss::Finite(_)) => true,
            (Loss::Finite(before), Loss::Finite(after)) => after < before,
            _ => false,
        };
        let mut hero = self.hero;
        if self.specials.is_empty() {
            // 普通伤害只在反击次数减少时下降。
            let defense = self.monster.defense.0;
            let remaining = self.monster.health.0 - 1;
            let damage = hero.attack.saturating_sub(defense);
            let next = match remaining.checked_div(damage) {
                None => 1,
                Some(0) => return result,
                Some(turns) => remaining / turns + 1,
            };
            hero.attack = defense.saturating_add(next);
        } else {
            // 固定反击和模仿时损失单调不增。跳过连这个下界都无法改善的区间。
            loop {
                let mut lo = hero.attack;
                let mut hi = u32::MAX;
                let possible = |attack| {
                    improves(
                        self.evaluate(HeroStats { attack, ..hero }, hero.attack)
                            .loss,
                    )
                };
                if lo == hi || !possible(hi) {
                    return result;
                }
                while hi - lo > 1 {
                    let mid = lo + (hi - lo) / 2;
                    if possible(mid) {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                hero.attack = hi;
                if improves(self.calculate(hero).loss) {
                    break;
                }
            }
        }
        let after = self.calculate(hero).loss;
        if improves(after)
            && let Loss::Finite(n) = after
        {
            result.critical = Some(u64::from(hero.attack - self.hero.attack));
            if let Loss::Finite(before) = result.loss {
                result.attack_saving = Some(before - n);
            }
        }
        result
    }
}
