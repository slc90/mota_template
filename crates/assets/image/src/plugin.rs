use crate::ImageGroup;
use crate::{characters::*, effects, items::*, monsters::*, terrains::*};
use bevy::prelude::*;

/// 注册这座塔的图片素材树，由 `mota_image` 在启动时加载。
pub struct ProjectImagePlugin;

impl Plugin for ProjectImagePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(ImageGroup {
            name: "图片",
            entries: vec![
                ImageGroup {
                    name: "地形",
                    entries: vec![
                        FLOOR.into(),
                        WALL.into(),
                        DARK_WALL.into(),
                        ICE_WALL.into(),
                        DARK_ICE.into(),
                        LAVA.into(),
                        DARK_LAVA.into(),
                        PORTAL_WALL.into(),
                        NET.into(),
                        BLUE_DOOR.into(),
                        RED_DOOR.into(),
                        GREEN_DOOR.into(),
                        IRON_DOOR.into(),
                        PLATE_UP.into(),
                        PLATE_DOWN.into(),
                        SWITCH_OFF.into(),
                        SWITCH_ON.into(),
                        GATE_OPEN.into(),
                        SPIKES_UP.into(),
                        SPIKES_DOWN.into(),
                        STAIRS.into(),
                        YELLOW_DOOR.into(),
                    ],
                }
                .into(),
                ImageGroup {
                    name: "道具",
                    entries: vec![
                        YELLOW_KEY.into(),
                        RED_POTION.into(),
                        IRON_SWORD.into(),
                        FROST_SWORD.into(),
                        IRON_SHIELD.into(),
                        PICKAXE.into(),
                        ICE_PICK.into(),
                        FROST_BADGE.into(),
                        EARTHQUAKE.into(),
                        DOOR_WAND.into(),
                        MASTER_KEY.into(),
                        BOMB.into(),
                        HOLY_HAMMER.into(),
                        DIVINE_SWORD.into(),
                        SYMMETRY_FLYER.into(),
                        ASCENDER.into(),
                        DESCENDER.into(),
                        ANTIDOTE.into(),
                        WEAKNESS_CURE.into(),
                        SLOWNESS_CURE.into(),
                        CURSE_CURE.into(),
                        BLUE_GEM.into(),
                        TELEPORTER.into(),
                        DETECTOR.into(),
                        HOLY_CROSS.into(),
                        LUCKY_COIN.into(),
                        DRAGON_DAGGER.into(),
                    ],
                }
                .into(),
                ImageGroup {
                    name: "技能",
                    entries: vec![
                        crate::skills::DOUBLE_SLASH.into(),
                        crate::skills::BARRIER.into(),
                        crate::skills::WARD.into(),
                    ],
                }
                .into(),
                ImageGroup {
                    name: "怪物",
                    entries: vec![GREEN_SLIME.into(), BAT.into(), DRAGON.into()],
                }
                .into(),
                ImageGroup {
                    name: "角色",
                    entries: vec![
                        HERO.into(),
                        HERO_WALK.into(),
                        MAIDEN.into(),
                        MAIDEN_WALK.into(),
                        STATUES.into(),
                        MERCHANTS.into(),
                        GUARD_PORTRAIT.into(),
                        HERO_PORTRAIT.into(),
                    ],
                }
                .into(),
                ImageGroup {
                    name: "图块",
                    entries: vec![TILESET.into()],
                }
                .into(),
                ImageGroup {
                    name: "特效",
                    entries: vec![
                        ImageGroup {
                            name: "攻击",
                            entries: vec![effects::ATTACK_1.into(), effects::ATTACK_2.into()],
                        }
                        .into(),
                        effects::SUPPORT.into(),
                    ],
                }
                .into(),
            ],
        });
    }
}
