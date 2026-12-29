use bevy::prelude::*;

/// 对象占用的每一格采用相同的通行与接触规则。
#[derive(Component, Clone, Copy, Reflect, PartialEq, Eq)]
#[reflect(Component)]
pub enum Passage {
    /// 只阻挡通行。
    Blocked,
    /// 留在相邻格交互。
    OnBump,
    /// 可以进入，落脚后交互。
    OnEnter,
}
