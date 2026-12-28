use mota_project_database::attributes::{Attack, Defense, Health, Shield};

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
    if monster.health.0 == 0 {
        return Outcome::Victory {
            hero_health: hero.health,
        };
    }
    let strike = hero.damage_to(&monster);
    let counter = monster.damage_to(&hero);
    let hero_hp = u64::from(hero.health.0);
    let monster_hp = u64::from(monster.health.0);
    let shield = u64::from(shield.0);

    // 勇士能破防时，反击次数至多为怪物生命减一。用 u64 容纳总伤害和护盾。
    if let Some(counters) = (monster_hp - 1).checked_div(strike) {
        let loss = (counters * counter).saturating_sub(shield);
        if loss < hero_hp {
            return Outcome::Victory {
                hero_health: Health((hero_hp - loss) as u32),
            };
        }
    }

    if counter == 0 {
        return Outcome::Stalemate;
    }
    // 致命反击前勇士在该回合也攻击了一次，此时怪物尚未被击败。
    let rounds = (hero_hp + shield).div_ceil(counter);
    Outcome::Defeat {
        monster_health: Health((monster_hp - rounds * strike) as u32),
    }
}
