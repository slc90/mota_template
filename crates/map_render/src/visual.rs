use crate::MapAnimation;
use bevy::prelude::*;
use mota_animation::{Animation, Source};
use mota_image::LoadedImages;

/// 对象定义提供的静态外观，进入楼层时才解析图片句柄。
#[derive(Component)]
pub struct Appearance(pub Source);

/// 指定地图上的显示宽高，省略时使用素材帧的原始尺寸。
#[derive(Component)]
pub struct SpriteSize(pub Vec2);

/// 播放进度由当前画面的渲染子实体持有。
#[derive(Component)]
pub struct IdleAnimation(pub Animation);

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
    let mut objects = world.query::<(
        Entity,
        &Appearance,
        Option<&IdleAnimation>,
        Option<&SpriteSize>,
    )>();
    let children = world
        .get::<Children>(root)
        .into_iter()
        .flat_map(|list| list.iter());
    let mut prepared = Vec::new();
    for (entity, appearance, idle, size) in objects.iter_many(world, children).flatten() {
        let mut sprite = sprite(appearance.0, world)?;
        sprite.custom_size = size.map(|size| size.0);
        let animation = idle
            .map(|idle| MapAnimation::new(idle.0, world))
            .transpose()?;
        prepared.push((entity, sprite, animation));
    }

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
    Ok(())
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
