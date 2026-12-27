use crate::{GameEvent, Target};
use bevy::prelude::*;

/// 判定的组合结构，同时供运行和查看使用。
#[derive(Clone, Debug)]
pub enum Predicate {
    /// 依赖本局游戏状态的判断。
    Test,
    /// 判断消息来源的角色。
    Source(Target),
    /// 子条件全部成立。
    All(Vec<Self>),
    /// 至少一个子条件成立。
    Any(Vec<Self>),
    /// 反转整个子表达式。
    Not(Box<Self>),
}

/// 流程图上的简短条件和可选的补充说明。两者都不参与游戏判定。
pub struct ConditionText {
    pub(crate) title: String,
    pub(crate) explanation: Option<String>,
}

impl ConditionText {
    /// 给复杂条件提供简短标题和完整说明。
    pub fn explained(title: &str, explanation: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            explanation: Some(explanation.into()),
        }
    }
}

impl From<&str> for ConditionText {
    fn from(title: &str) -> Self {
        title.to_owned().into()
    }
}

impl From<String> for ConditionText {
    fn from(title: String) -> Self {
        Self {
            title,
            explanation: None,
        }
    }
}

/// 对当前消息与只读游戏状态做判定。
pub trait Condition<M: GameEvent>: Send + Sync + 'static {
    /// 返回条件的真值。
    fn check(&self, event: &M, world: &World) -> bool;
    /// 区分普通叶节点和结构化组合条件。
    fn predicate(&self) -> Predicate {
        Predicate::Test
    }
}

/// 全部满足。
pub struct All<T>(pub T);
/// 至少满足其中一条。
pub struct Any<T>(pub T);
/// 反转判定结果。
pub struct Not<T>(pub T);
impl<M: GameEvent, T: Condition<M>> Condition<M> for Not<T> {
    fn check(&self, event: &M, world: &World) -> bool {
        !self.0.check(event, world)
    }
    fn predicate(&self) -> Predicate {
        Predicate::Not(Box::new(self.0.predicate()))
    }
}
macro_rules! combine {
    (@initial All)=>{true};
    (@initial Any)=>{false};
    ($wrapper:ident,$logic:tt,$($n:tt:$t:ident),+)=>{
        impl<M:GameEvent,$($t:Condition<M>),+> Condition<M> for $wrapper<($($t,)+)>{
            fn check(&self,event:&M,world:&World)->bool{combine!(@initial $wrapper) $($logic self.0.$n.check(event,world))+}
            fn predicate(&self)->Predicate{Predicate::$wrapper(vec![$(self.0.$n.predicate()),+])}
        }
    }
}
macro_rules! pairs{
    ($($types:tt)*)=>{
        combine!(All,&&,$($types)*);
        combine!(Any,||,$($types)*);
    }
}
pairs!(0:A,1:B);
pairs!(0:A,1:B,2:C);
pairs!(0:A,1:B,2:C,3:D);
