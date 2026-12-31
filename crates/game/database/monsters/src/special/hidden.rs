use super::SpecialAttribute;
use crate::MonsterInfo;
use bevy::prelude::IVec2;

/// 潜伏。
pub struct Hidden(
    /// 探测半径。
    pub u32,
);

impl SpecialAttribute for Hidden {
    fn name(&self) -> &'static str {
        "潜伏"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!("持有探知器并靠近至 {} 格内才能看见。", self.0)
    }

    fn visible(&self, detector: Option<IVec2>) -> bool {
        detector.is_some_and(|offset| offset.abs().max_element() <= self.0 as i32)
    }
}
