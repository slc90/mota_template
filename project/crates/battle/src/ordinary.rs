use mota_project_database::attributes::{Attack, Defense, Health, Shield};
use std::fmt;

/// 参与本次战斗的当前属性。
pub struct Combatant {
    /// 剩余生命。
    pub health: Health,
    /// 本次攻击力。
    pub attack: Attack,
    /// 本次防御力。
    pub defense: Defense,
}

impl Combatant {
    fn damage_to(&self, other: &Self) -> u64 {
        u64::from(self.attack.0.saturating_sub(other.defense.0))
    }
}

/// 击败怪物所需的生命损失，不以勇士当前生命为上限。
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

/// 普通战斗的预计损失和单独提升攻防的收益。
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

/// 按勇士先攻计算击败怪物前的反击次数，每场战斗只抵扣一次护盾。
pub fn estimate_loss(hero: &Combatant, monster: &Combatant, shield: Shield) -> Loss {
    forecast(hero, monster, shield).loss
}

/// 根据反击次数直接求出下一次攻击临界。
pub fn forecast(hero: &Combatant, monster: &Combatant, shield: Shield) -> Forecast {
    let unharmed = Forecast {
        loss: Loss::Finite(0),
        critical: None,
        attack_saving: None,
        defense_saving: Some(0),
    };
    if monster.health.0 == 0 {
        return unharmed;
    }
    let damage = hero.damage_to(monster);
    let remaining = u64::from(monster.health.0 - 1);
    let Some(counters) = remaining.checked_div(damage) else {
        return Forecast {
            loss: Loss::Infinite,
            critical: Some(u64::from(monster.defense.0 - hero.attack.0) + 1),
            attack_saving: None,
            defense_saving: None,
        };
    };
    // 反击次数和单次伤害都不超过 u32 的上限，乘积用 u64 保存。
    let counter = monster.damage_to(hero);
    let loss = (counters * counter).saturating_sub(u64::from(shield.0));
    if loss == 0 {
        return unharmed;
    }
    // 要减少反击，勇士须在当前反击次数内击败怪物。重新整除可计入一次跳过的多轮。
    let next_damage = remaining / counters + 1;
    let saved_counters = counters - remaining / next_damage;
    Forecast {
        loss: Loss::Finite(loss),
        critical: Some(next_damage - damage),
        attack_saving: Some(loss.min(saved_counters * counter)),
        defense_saving: Some(loss.min(counters)),
    }
}

/// 战斗结束时的胜负和幸存者的生命。
pub enum Outcome {
    /// 怪物被击败。
    Victory {
        /// 护盾抵扣后勇士剩余的生命。
        hero_health: Health,
    },
    /// 勇士生命耗尽。
    Defeat {
        /// 最后一次反击前怪物剩余的生命。
        monster_health: Health,
    },
    /// 双方均无法造成伤害，生命不变，勇士判负。
    Stalemate,
}

/// 勇士先攻。按致命一击前的反击次数结算整场战斗，不逐回合模拟。
pub fn resolve(hero: Combatant, monster: Combatant, shield: Shield) -> Outcome {
    if hero.health.0 == 0 {
        return Outcome::Defeat {
            monster_health: monster.health,
        };
    }
    let hero_hp = u64::from(hero.health.0);
    if let Loss::Finite(loss) = estimate_loss(&hero, &monster, shield)
        && loss < hero_hp
    {
        return Outcome::Victory {
            hero_health: Health((hero_hp - loss) as u32),
        };
    }
    let counter = monster.damage_to(&hero);
    if counter == 0 {
        return Outcome::Stalemate;
    }
    // 致命反击前勇士在该回合也攻击了一次，此时怪物尚未被击败。
    let rounds = (hero_hp + u64::from(shield.0)).div_ceil(counter);
    let monster_hp = u64::from(monster.health.0);
    Outcome::Defeat {
        monster_health: Health((monster_hp - rounds * hero.damage_to(&monster)) as u32),
    }
}
