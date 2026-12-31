use bevy::prelude::IVec2;

/// 勇士落脚时的相对位置。所有怪物移动前先确定触发范围。
pub struct Nearby<'a> {
    /// 从勇士落脚格到怪物战斗格的偏移。
    pub offset: IVec2,
    /// 勇士另一侧的对称位置是否有同种怪物。
    pub opposite: &'a dyn Fn() -> bool,
}

impl Nearby<'_> {
    /// 是否在上下左右相邻的一格。
    pub fn adjacent(&self) -> bool {
        self.offset.abs().element_sum() == 1
    }
}

/// 同一落脚格的怪物攻击顺序。
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum StepOrder {
    /// 所有领域先扣血。
    Zone,
    /// 再按剩余生命结算横向夹击。
    Horizontal,
    /// 纵向夹击。
    Vertical,
    /// 最后处理阻击。
    Repulse,
}

/// 已经触发的落脚效果。依次结算，每项都使用勇士最新的生命。
pub trait StepEffect: Send + Sync {
    /// 按触发方向确定结算次序。
    fn order(&self, offset: IVec2) -> StepOrder;

    /// 本次生命损失。需要限制伤害时才估算单场战斗损失。
    fn loss(&self, health: u32, forecast: &dyn Fn() -> Option<u64>) -> u32;

    /// 勇士存活时怪物是否向后退一格。
    fn retreat(&self) -> bool {
        false
    }
}
