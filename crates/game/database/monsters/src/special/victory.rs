use crate::MonsterForm;

/// 击败一只怪物后施加给勇士的变化。
#[derive(Default)]
pub struct Victory {
    /// 本次击杀计入之前的仇恨值。
    pub hatred: u32,
    /// 增加的中毒层数。
    pub poison: u32,
    /// 增加的衰弱层数。
    pub weakness: u32,
    /// 增加的迟缓层数。
    pub slow: u32,
    /// 是否施加诅咒。
    pub curse: bool,
    /// 永久扣除的基础攻击。
    pub attack_loss: u32,
    /// 永久扣除的基础防御。
    pub defense_loss: u32,
}

/// 怪物被击败时的去向，等待重生时不立即变身。
#[derive(Default)]
pub struct Defeat {
    /// 暂时离场，下一次进入本层时重新出现。
    pub respawn: bool,
    /// 接替原怪物的类型。
    pub form: Option<&'static dyn MonsterForm>,
}
