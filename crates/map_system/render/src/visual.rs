use crate::MapAnimation;
use bevy::prelude::*;
use mota_animation::Source;
use mota_appearance::{Appearance, IdleAnimation, SpriteSize};
use mota_image::LoadedImages;

/// 游戏对象的主精灵，组合动画的各层挂在它下面。
#[derive(Component, Reflect)]
#[reflect(Component)]
#[require(crate::SpriteOffset)]
pub struct MapSprite;

pub(super) fn sprite(source: Source, world: &World) -> Result<Sprite> {
    match source {
        Source::Atlas(frame) => frame.sprite(world),
        Source::Image(info) => {
            let image = world
                .resource::<LoadedImages>()
                .image(info)
                .ok_or_else(|| format!("图片未加载：{}", info.image.path))?;
            Ok(Sprite::from_image(image.clone()))
        }
    }
}

/// 为地图的直接子对象创建画面。先解析整层素材，任一对象失败时不挂载部分画面。
pub fn show_map(world: &mut World, root: Entity) -> Result {
    prepare_map(world, root, None)?.show(world);
    Ok(())
}

/// 解析目标地图的画面，换层时一并准备尚在原层的勇士。
pub fn prepare_map(world: &World, root: Entity, arriving: Option<Entity>) -> Result<PreparedMap> {
    let children = world
        .get::<Children>(root)
        .into_iter()
        .flat_map(|list| list.iter());
    let mut prepared = Vec::new();
    for entity in children.chain(arriving) {
        let Some(appearance) = world.get::<Appearance>(entity) else {
            continue;
        };
        let size = world.get::<SpriteSize>(entity);
        let idle = world.get::<IdleAnimation>(entity);
        let mut sprite = sprite(appearance.0, world)?;
        sprite.custom_size = size.map(|size| size.0);
        let animation = idle
            .map(|idle| MapAnimation::new(idle.0, world))
            .transpose()?;
        prepared.push((entity, sprite, animation));
    }

    Ok(PreparedMap { root, prepared })
}

/// 所有素材解析成功后才可以替换旧画面。
pub struct PreparedMap {
    root: Entity,
    prepared: Vec<(Entity, Sprite, Option<MapAnimation>)>,
}

impl PreparedMap {
    /// 挂载地图的渲染子实体。
    pub fn show(self, world: &mut World) {
        let Self { root, prepared } = self;
        // 让 Bevy 沿父子关系传播变换和可见性，具体位置和绘制顺序只写在精灵上。
        world
            .entity_mut(root)
            .insert((Transform::IDENTITY, Visibility::Inherited));
        for (entity, sprite, animation) in prepared {
            world
                .entity_mut(entity)
                .insert((Transform::IDENTITY, Visibility::Inherited));
            let mut visual = world.spawn((ChildOf(entity), MapSprite, sprite));
            if let Some(animation) = animation {
                visual.insert(animation);
            }
        }
    }
}

/// 只销毁该层的渲染子树，保留对象及其游戏状态。
pub fn hide_map(world: &mut World, root: Entity) {
    let mut sprites = world.query_filtered::<(Entity, &ChildOf), With<MapSprite>>();
    let visuals: Vec<_> = sprites
        .iter(world)
        .filter_map(|(sprite, owner)| {
            let owner = owner.parent();
            (world.get::<ChildOf>(owner)?.parent() == root).then_some((sprite, owner))
        })
        .collect();
    for (sprite, owner) in visuals {
        world.despawn(sprite);
        world
            .entity_mut(owner)
            .remove_with_requires::<(Transform, Visibility)>();
    }
    world
        .entity_mut(root)
        .remove_with_requires::<(Transform, Visibility)>();
}
