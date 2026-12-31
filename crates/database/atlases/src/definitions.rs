//! 角色、怪物和特效图集的切分规则。

use crate::{AtlasInfo, AtlasLayout, AtlasPlugin};
use bevy::prelude::*;
use mota_image::effects::ATTACK_1;
use mota_image::monsters::{BAT, DRAGON, GREEN_SLIME};

/// 四行依次朝下、左、右、上，每行四帧。
pub const HERO_ATLAS: AtlasInfo = AtlasInfo {
    image: mota_image::characters::HERO_WALK,
    layout: AtlasLayout {
        frame_width: 32,
        frame_height: 33,
        columns: 4,
        rows: 4,
    },
};

/// 女子的四向行走图集。
pub const MAIDEN_ATLAS: AtlasInfo = AtlasInfo {
    image: mota_image::characters::MAIDEN_WALK,
    layout: HERO_ATLAS.layout,
};

/// 神像与人物图集。
pub const STATUE_ATLAS: AtlasInfo = AtlasInfo {
    image: mota_image::characters::STATUES,
    layout: AtlasLayout {
        frame_width: 32,
        frame_height: 32,
        columns: 4,
        rows: 4,
    },
};

/// 商人与人物图集。
pub const MERCHANT_ATLAS: AtlasInfo = AtlasInfo {
    image: mota_image::characters::MERCHANTS,
    layout: STATUE_ATLAS.layout,
};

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

/// 领域伤害使用原图左上角的两个完整漩涡帧。
pub const SUPPORT_ATLAS: AtlasInfo = AtlasInfo {
    image: mota_image::effects::SUPPORT,
    layout: AtlasLayout {
        frame_width: 192,
        frame_height: 192,
        columns: 2,
        rows: 1,
    },
};

/// 供布局加载和数据库浏览共用的图集目录。
pub const ATLASES: &[AtlasInfo] = &[
    GREEN_SLIME_ATLAS,
    BAT_ATLAS,
    DRAGON_ATLAS,
    ATTACK_ATLAS,
    SUPPORT_ATLAS,
    HERO_ATLAS,
    MAIDEN_ATLAS,
    STATUE_ATLAS,
    MERCHANT_ATLAS,
];

/// 在地图场景实例化之前准备本塔的图集。
pub struct ProjectAtlasPlugin;
impl Plugin for ProjectAtlasPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(AtlasPlugin(ATLASES));
    }
}
