/// 每次估算都重新读取的勇士战斗属性。
pub struct Opponent {
    /// 当前生命。
    pub health: u32,
    /// 当前攻击力。
    pub attack: u32,
    /// 怪物据此计算自身攻击或额外伤害。寻找临界时可暂时固定该值。
    pub reactive_attack: u32,
    /// 当前防御力。
    pub defense: u32,
    /// 每场战斗可抵扣的护盾。
    pub shield: u32,
    /// 之前积累的仇恨。
    pub hatred: u32,
    /// 是否持有圣十字架。
    pub holy_cross: bool,
    /// 是否持有屠龙匕首。
    pub dragon_dagger: bool,
}

/// 属性对本场战斗的修正。防御下限在替换攻防之后统一生效。
#[derive(Default)]
pub struct Combat {
    /// 替换怪物的攻击力。
    pub attack: Option<u32>,
    /// 替换怪物的防御力。
    pub defense: Option<u32>,
    /// 怪物防御力的最低值。
    pub min_defense: u32,
    /// 当前条件下无法击败怪物。
    pub blocked: bool,
    /// 勇士每击扣除怪物防御后的伤害翻倍。
    pub double_hero_damage: bool,
    /// 怪物攻击时无视勇士防御。
    pub ignore_defense: bool,
    /// 战斗开始时可被护盾抵扣的伤害。
    pub opening: u128,
    /// 战斗开始时绕过护盾的伤害。
    pub direct: u128,
    /// 勇士出手前怪物额外攻击的回合数。
    pub extra_rounds: u128,
    /// 每回合攻击次数，未指定时为一次。
    pub hits: Option<u32>,
    /// 勇士每次出手时受到的额外伤害。
    pub per_attack: u128,
    /// 获胜时至少损失的生命。
    pub min_loss: u128,
}

/// 同一组等额攻击及其伤害修正。
pub struct Hits {
    /// 每击扣除防御后的伤害。
    pub strike: u128,
    /// 穿过护盾的总伤害。
    pub exposed: u128,
    /// 计入异常状态后的伤害百分比。
    pub scale: u128,
}
