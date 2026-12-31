use super::{Defeat, SpecialAttribute};
use crate::MonsterInfo;

/// 重生。
pub struct Respawn;

impl SpecialAttribute for Respawn {
    fn name(&self) -> &'static str {
        "重生"
    }

    fn effect(&self, _info: &MonsterInfo) -> String {
        "离开本层再回来时重生。".into()
    }

    fn defeated(&self, change: &mut Defeat) {
        change.respawn = true;
    }
}
