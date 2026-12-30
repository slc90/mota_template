use crate::MapAnimation;
use bevy::prelude::*;
use mota_animation::Source;
use mota_appearance::{Appearance, IdleAnimation, RenderOrder, SpriteSize};
use mota_grid::{GridPosition, GridSize, MapSize};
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

/// 为地图上还没有主精灵的对象创建画面，保留其他对象的动画进度。
pub fn show_map(world: &mut World, root: Entity) -> Result {
    let missing = children(world, root).filter(|&entity| {
        !children(world, entity).any(|child| world.get::<MapSprite>(child).is_some())
    });
    let scene = prepare(world, world, root, missing)?;
    scene.show(world);
    Ok(())
}

/// 解析目标地图的画面，换层时一并准备尚在原层的勇士。
pub fn prepare_map(world: &World, root: Entity, arriving: Option<Entity>) -> Result<PreparedMap> {
    prepare(world, world, root, children(world, root).chain(arriving))
}

fn children(world: &World, root: Entity) -> impl Iterator<Item = Entity> + '_ {
    world
        .get::<Children>(root)
        .into_iter()
        .flat_map(|list| list.iter())
}

fn prepare(
    world: &World,
    source: &World,
    root: Entity,
    objects: impl Iterator<Item = Entity>,
) -> Result<PreparedMap> {
    let mut prepared = Vec::new();
    for entity in objects {
        let Some(appearance) = source.get::<Appearance>(entity) else {
            continue;
        };
        let size = source.get::<SpriteSize>(entity);
        let idle = source.get::<IdleAnimation>(entity);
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

/// 在当前世界绘制另一世界的静态楼层。只复制排版所需的组件，游戏规则仍只看到本局的对象。
/// 返回画面根实体以及每个原对象在画面中的主精灵，便于添加伤害等标注。
pub fn show_still(
    world: &mut World,
    source: &World,
    map: Entity,
) -> Result<(Entity, Vec<(Entity, Entity)>)> {
    let scene = prepare(world, source, map, children(source, map))?;
    let size = source.get::<MapSize>(map).ok_or("找不到楼层尺寸")?;
    let root = world
        .spawn((size.clone(), Transform::IDENTITY, Visibility::Inherited))
        .id();
    let mut sprites = Vec::with_capacity(scene.prepared.len());
    for (id, mut sprite, animation) in scene.prepared {
        let original = source.entity(id);
        let Some(position) = original.get::<GridPosition>() else {
            continue;
        };
        let object = world
            .spawn((
                ChildOf(root),
                position.clone(),
                original.get::<GridSize>().copied().unwrap_or_default(),
                original.get::<RenderOrder>().copied().unwrap_or_default(),
                Transform::IDENTITY,
                Visibility::Inherited,
            ))
            .id();
        let visual = world.spawn((ChildOf(object), MapSprite)).id();
        if let Some(mut animation) = animation {
            // 组合动画也要画出首帧。预览期间不运行地图动画系统。
            animation.draw(visual, &mut sprite, &mut world.commands());
            world.entity_mut(visual).insert(animation);
        }
        world.entity_mut(visual).insert(sprite);
        sprites.push((id, visual));
    }
    world.flush();
    Ok((root, sprites))
}
