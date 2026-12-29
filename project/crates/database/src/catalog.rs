mod animation;
mod objects;
mod pictures;

use crate::{
    animations::ANIMATIONS, atlases::ATLASES, characters::Hero, items::*, monsters::*,
    shops::GoldShop, terrains::*,
};
use mota_database::{Category, Database};

/// 按制作者指定的顺序提供所有分类，包括未在地图中使用的对象。
pub fn database() -> Database {
    vec![
        Category::new("地形", [])
            .object::<Floor>()
            .object::<Wall>()
            .object::<Stairs>()
            .object::<YellowDoor>()
            .object::<StoryTrigger>()
            .browse(|d| d.name().into(), objects::terrain),
        Category::new("怪物", [])
            .object::<GreenSlime>()
            .object::<SturdyGreenSlime>()
            .object::<Bat>()
            .object::<Dragon>()
            .browse(|d| d.name.into(), objects::monster),
        Category::new("道具", [])
            .object::<YellowKey>()
            .object::<RedPotion>()
            .object::<BlueGem>()
            .object::<Teleporter>()
            .browse(|d| d.image.name.into(), objects::item),
        Category::new("角色", [])
            .object::<Hero>()
            .browse(|d| d.image.name.into(), objects::character),
        Category::new("商店", [])
            .object::<GoldShop>()
            .browse(|d| d.name.into(), objects::shop),
        Category::new("图集", ATLASES.iter().copied())
            .browse(pictures::atlas_name, pictures::atlas),
        Category::new("动画", ANIMATIONS.iter().copied())
            .browse(|d| d.name.into(), animation::details),
    ]
}
