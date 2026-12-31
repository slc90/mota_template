use bevy::prelude::*;
use mota_animation::Source;
use mota_appearance::{Appearance, RenderOrder, SpriteSize};
use mota_atlas::{AtlasFrame, MERCHANT_ATLAS};
use mota_object::{DatabaseObject, InteractiveLayer, ObjectDefinition};

/// 在地图上交谈的角色，不参与队伍切换。
pub struct Npc {
    /// 角色名称。
    pub name: &'static str,
    /// 地图上的角色图。
    pub appearance: AtlasFrame,
}

impl ObjectDefinition for Npc {
    fn scene(self) -> impl Scene {
        let Self { name, appearance } = self;
        bsn! {
            Name(name) InteractiveLayer RenderOrder::Normal(10)
            template(move |_| Ok(Appearance(Source::Atlas(appearance))))
            template(move |_| Ok(SpriteSize(Vec2::splat(64.))))
        }
    }
}

/// 一楼守卫。
#[derive(Component, Default)]
#[require(mota_object::Passage = mota_object::Passage::OnBump)]
pub struct Guard;

impl DatabaseObject for Guard {
    type Definition = Npc;
    const DEFINITION: Npc = Npc {
        name: "守卫",
        appearance: MERCHANT_ATLAS.frame(8),
    };
}
