use bevy::prelude::*;
use mota_event::FlowId;

/// 正在接管勇士的流程。只有编排时明确指定的后续剧情才能加入。
#[derive(Component)]
pub struct ControlOwner(Vec<FlowId>);

impl ControlOwner {
    /// 记录首次接管操作权的流程。
    pub fn new(id: FlowId) -> Self {
        Self(vec![id])
    }

    /// 本次行为是否有权处理玩家的答复。
    pub fn contains(&self, id: FlowId) -> bool {
        self.0.contains(&id)
    }

    /// 允许指定剧情中的一次联动。结束后双方各自交还操作权。
    pub fn join(&mut self, id: FlowId) {
        self.0.push(id);
    }

    /// 当前唯一持有者，供后续流程检查接续条件。
    pub fn sole(&self) -> Option<FlowId> {
        match self.0.as_slice() {
            [id] => Some(*id),
            _ => None,
        }
    }

    /// 仅移除本次流程的占用。最后一个持有者退出时才恢复自由行动。
    pub fn release(&mut self, id: FlowId) -> bool {
        let Some(i) = self.0.iter().position(|owner| *owner == id) else {
            return false;
        };
        self.0.swap_remove(i);
        self.0.is_empty()
    }
}

impl std::fmt::Display for ControlOwner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, id) in self.0.iter().enumerate() {
            if i > 0 {
                write!(f, "、")?;
            }
            write!(f, "{id}")?;
        }
        Ok(())
    }
}
