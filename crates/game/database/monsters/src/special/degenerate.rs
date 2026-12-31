use super::{SpecialAttribute, Victory};
use crate::MonsterInfo;

/// 退化。
pub struct Degenerate(
    /// 攻击降低值。
    pub u32,
    /// 防御降低值。
    pub u32,
);

impl SpecialAttribute for Degenerate {
    fn name(&self) -> &'static str {
        "退化"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        format!(
            "战后攻击永久降低 {} 点，防御永久降低 {} 点。",
            self.0, self.1
        )
    }

    fn victory(&self, changes: &mut Victory) {
        changes.attack_loss += self.0;
        changes.defense_loss += self.1;
    }
}
