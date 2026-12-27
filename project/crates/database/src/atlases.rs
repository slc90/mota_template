//! 怪物和特效图集的切分规则。

use bevy::prelude::*;
use mota_atlas::{AtlasInfo, AtlasLayout, AtlasPlugin};
use mota_project_images::effects::ATTACK_1;
use mota_project_images::monsters::{BAT, DRAGON, GREEN_SLIME};

/// 绿头怪图集。
pub const GREEN_SLIME_ATLAS: AtlasInfo = AtlasInfo {
    image: GREEN_SLIME,
    layout: AtlasLayout {
        frame_width: 64,
        frame_height: 64,
        columns: 4,
        rows: 1,
    },
};

/// 小蝙蝠图集。
pub const BAT_ATLAS: AtlasInfo = AtlasInfo {
    image: BAT,
    layout: AtlasLayout {
        frame_width: 64,
        frame_height: 64,
        columns: 4,
        rows: 1,
    },
};

/// 红龙图集。
pub const DRAGON_ATLAS: AtlasInfo = AtlasInfo {
    image: DRAGON,
    layout: AtlasLayout {
        frame_width: 192,
        frame_height: 192,
        columns: 4,
        rows: 1,
    },
};

/// 攻击特效的闪光、光环和斩击。
pub const ATTACK_ATLAS: AtlasInfo = AtlasInfo {
    image: ATTACK_1,
    layout: AtlasLayout {
        frame_width: 192,
        frame_height: 192,
        columns: 5,
        rows: 2,
    },
};

/// 供布局加载和数据库浏览共用的图集目录。
pub const ATLASES: &[AtlasInfo] = &[GREEN_SLIME_ATLAS, BAT_ATLAS, DRAGON_ATLAS, ATTACK_ATLAS];

/// 在地图场景实例化之前准备本塔的图集。
pub struct ProjectAtlasPlugin;
impl Plugin for ProjectAtlasPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AtlasPlugin(ATLASES));
    }
}
