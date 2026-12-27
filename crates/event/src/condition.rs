use crate::{Describe, GameEvent, Target};
use bevy::prelude::*;

/// 判定的组合结构，同时供运行和查看使用。
#[derive(Clone, Debug)]
pub enum Predicate {
    /// 带入参数的具体判断。
    Test(String),
    /// 判断消息来源的角色。
    Source {
        /// 消息来源必须具有的标记。
        role: Target,
        /// 动作名称，例如「击败」或「打开」。
        verb: &'static str,
    },
    /// 子条件全部成立。
    All(Vec<Self>),
    /// 至少一个子条件成立。
    Any(Vec<Self>),
    /// 反转整个子表达式。
    Not(Box<Self>),
}

impl Predicate {
    /// 每一项的缩进层数和文字，保留原有嵌套层次。
    pub fn lines(&self) -> Vec<(usize, String)> {
        let mut rows = Vec::new();
        self.append(0, &mut rows);
        rows
    }
    fn append(&self, depth: usize, rows: &mut Vec<(usize, String)>) {
        let title = match self {
            Self::Test(label) => label.clone(),
            Self::Source { role, verb } => format!("{verb}{}", role.name()),
            Self::All(_) => "全部满足".into(),
            Self::Any(_) => "任一满足".into(),
            Self::Not(_) => "取反".into(),
        };
        rows.push((depth, title));
        match self {
            Self::Not(inner) => inner.append(depth + 1, rows),
            Self::Any(parts) | Self::All(parts) => {
                for part in parts {
                    part.append(depth + 1, rows)
                }
            }
            _ => {}
        }
    }
}

/// 对当前消息与只读游戏状态做判定。
pub trait Condition<M: GameEvent>: Describe {
    /// 返回条件的真值。
    fn check(&self, event: &M, world: &World) -> bool;
    /// 区分普通叶节点和结构化组合条件。
    fn predicate(&self) -> Predicate {
        Predicate::Test(self.describe())
    }
}

/// 全部满足。
pub struct All<T>(pub T);
/// 至少满足其中一条。
pub struct Any<T>(pub T);
/// 反转判定结果。
pub struct Not<T>(pub T);
impl<T: Describe> Describe for Not<T> {
    fn describe(&self) -> String {
        format!("非（{}）", self.0.describe())
    }
}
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
    ($wrapper:ident,$logic:tt,$word:literal,$($n:tt:$t:ident),+)=>{
        impl<$($t:Describe),+> Describe for $wrapper<($($t,)+)>{
            fn describe(&self) -> String {
                let parts = [$(self.0.$n.describe()),+];
                format!("（{}）", parts.join($word))
            }
        }
        impl<M:GameEvent,$($t:Condition<M>),+> Condition<M> for $wrapper<($($t,)+)>{
            fn check(&self,event:&M,world:&World)->bool{combine!(@initial $wrapper) $($logic self.0.$n.check(event,world))+}
            fn predicate(&self)->Predicate{Predicate::$wrapper(vec![$(self.0.$n.predicate()),+])}
        }
    }
}
macro_rules! pairs{
    ($($types:tt)*)=>{
        combine!(All,&&," 且 ",$($types)*);
        combine!(Any,||," 或 ",$($types)*);
    }
}
pairs!(0:A,1:B);
pairs!(0:A,1:B,2:C);
pairs!(0:A,1:B,2:C,3:D);
