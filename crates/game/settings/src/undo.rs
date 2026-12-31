/// 本局最多保留的手动撤回步数。
pub const MAX_UNDO_STEPS: usize = 100;
/// 战斗和行走伤害。
pub const BATTLE: bool = true;
/// 战斗允许撤回时，战败后立即恢复战前进度。
pub const AUTO_UNDO_DEFEAT: bool = true;
/// 拾取道具。
pub const PICKUP: bool = true;
/// 用钥匙开门。
pub const UNLOCK: bool = true;
/// 操作机关。
pub const MECHANISM: bool = true;
/// 金币商店购买属性。
pub const PURCHASE: bool = true;
/// 剧情交互。
pub const STORY: bool = true;
/// 物品商人处的单笔交易。
pub const TRADE: bool = true;
/// 单件装备穿脱。
pub const EQUIPMENT: bool = true;
