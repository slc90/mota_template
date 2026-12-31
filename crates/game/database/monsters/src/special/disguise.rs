use super::SpecialAttribute;
use crate::MonsterInfo;

/// 手册中可单独伪装的数值。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stat {
    /// 当前生命。
    Health,
    /// 战斗攻击力。
    Attack,
    /// 战斗防御力。
    Defense,
    /// 金币奖励。
    Gold,
    /// 经验奖励。
    Experience,
    /// 预计生命损失。
    Loss,
    /// 手册和地图上的攻击临界。
    Critical,
    /// 攻击临界减伤。
    AttackSaving,
    /// 防御加一减伤。
    DefenseSaving,
}

/// 伪装。
pub struct Disguise(
    /// 使用问号隐藏的手册数值。
    pub &'static [Stat],
);

impl SpecialAttribute for Disguise {
    fn name(&self) -> &'static str {
        "伪装"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        if self.masks(Stat::Critical) {
            "手册中部分数值和地图临界显示为 ???。".into()
        } else {
            "手册中部分数值显示为 ???。".into()
        }
    }

    fn masks(&self, stat: Stat) -> bool {
        self.0.contains(&stat)
    }
}
