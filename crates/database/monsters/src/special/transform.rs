use super::{Defeat, SpecialAttribute};
use crate::MonsterInfo;

/// 变身。
pub struct TransformInto(
    /// 变身后的怪物类型。
    pub &'static dyn crate::MonsterForm,
);

impl SpecialAttribute for TransformInto {
    fn name(&self) -> &'static str {
        "变身"
    }

    fn effect(&self, info: &MonsterInfo) -> String {
        if info.defeat().respawn {
            "重生优先，这只怪物不会变身。".into()
        } else {
            format!("被击败后变成{}。", self.0.name())
        }
    }

    fn defeated(&self, change: &mut Defeat) {
        change.form = Some(self.0);
    }
}
