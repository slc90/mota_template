//! 图片句柄在场景创建时解析，每个对象独立计时。

use bevy::{prelude::*, sprite::Anchor};
use mota_animation::{Animation, Frames, Playback, Source};
use mota_image::LoadedImages;

/// 由使用方控制地图动画何时推进。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnimateMap;

/// 一次地图动画的播放进度和绘制所需的图层。
#[derive(Component)]
pub struct MapAnimation {
    playback: Playback,
    frames: Visuals,
    layers: Vec<Entity>,
}

enum Visuals {
    Atlas(Sprite),
    Composite(Vec<Vec<(Sprite, Vec2)>>),
}

impl MapAnimation {
    /// 解析素材并验证各帧。组合动画的子精灵只负责绘制，不参与地图交互。
    pub fn new(clip: Animation, world: &World) -> Result<Self> {
        let playback =
            Playback::new(clip).ok_or_else(|| format!("动画「{}」没有有效的帧序列", clip.name))?;
        let frames = match clip.frames {
            Frames::Atlas { atlas, sequence } => {
                for frame in sequence {
                    if atlas.frame(frame.content).cell().is_none() {
                        return Err(format!(
                            "动画「{}」的帧索引 {} 越界",
                            clip.name, frame.content
                        )
                        .into());
                    }
                }
                Visuals::Atlas(atlas.frame(sequence[0].content).sprite(world)?)
            }
            Frames::Composite(sequence) => {
                let mut frames = Vec::new();
                for frame in sequence {
                    let mut layers = Vec::new();
                    for layer in frame.content {
                        let sprite = match layer.source {
                            Source::Atlas(frame) => frame.sprite(world)?,
                            Source::Image(info) => Sprite::from_image(
                                world
                                    .resource::<LoadedImages>()
                                    .image(info)
                                    .ok_or_else(|| {
                                        format!("动画「{}」缺少图片「{}」", clip.name, info.name)
                                    })?
                                    .clone(),
                            ),
                        };
                        layers.push((sprite, layer.offset.as_vec2()));
                    }
                    frames.push(layers);
                }
                Visuals::Composite(frames)
            }
        };
        Ok(Self {
            playback,
            frames,
            layers: Vec::new(),
        })
    }

    /// 当前在动画序列中的位置，重复使用同一张图时仍可区分。
    pub fn index(&self) -> usize {
        self.playback.index()
    }

    fn draw(&mut self, entity: Entity, sprite: &mut Sprite, commands: &mut Commands) {
        match &self.frames {
            Visuals::Atlas(base) => {
                if let [layer] = self.playback.layers()
                    && let Source::Atlas(frame) = layer.source
                {
                    if sprite.image != base.image
                        || sprite.texture_atlas.as_ref().map(|a| &a.layout)
                            != base.texture_atlas.as_ref().map(|a| &a.layout)
                    {
                        sprite.image = base.image.clone();
                        sprite.texture_atlas = base.texture_atlas.clone();
                    }
                    if let Some(atlas) = &mut sprite.texture_atlas {
                        atlas.index = frame.index;
                    }
                }
            }
            Visuals::Composite(frames) => {
                // 父实体保留占地、对齐点和排序位置，各帧复用已有的子精灵。
                sprite.color = Color::NONE;
                sprite.texture_atlas = None;
                let frame = &frames[self.index()];
                for (i, (image, offset)) in frame.iter().enumerate() {
                    let layer = if let Some(&child) = self.layers.get(i) {
                        child
                    } else {
                        let child = commands
                            .spawn((ChildOf(entity), Anchor::BOTTOM_CENTER))
                            .id();
                        self.layers.push(child);
                        child
                    };
                    commands.entity(layer).insert((
                        image.clone(),
                        Transform::from_translation(offset.extend(0.)),
                        Visibility::Inherited,
                    ));
                }
                for &child in &self.layers[frame.len()..] {
                    commands.entity(child).insert(Visibility::Hidden);
                }
            }
        }
    }
}

pub(super) fn advance(
    mut commands: Commands,
    time: Res<Time>,
    mut animations: Query<(Entity, &mut MapAnimation, &mut Sprite)>,
) {
    for (entity, mut animation, mut sprite) in &mut animations {
        let index = animation.index();
        if !animation.is_added() {
            if !animation.playback.is_playing() {
                continue;
            }
            animation.playback.advance(time.delta());
            if index == animation.index() {
                continue;
            }
        }
        animation.draw(entity, &mut sprite, &mut commands);
    }
}

// 图层只占当前对象与下一对象之间的深度，换帧和地图对象增减后仍按原顺序叠放。
pub(super) fn order_layers(
    maps: Query<&Children, With<mota_map::MapSize>>,
    animations: Query<(&ChildOf, &MapAnimation), With<Children>>,
    mut transforms: Query<&mut Transform, Without<MapAnimation>>,
) {
    for (parent, animation) in &animations {
        let Ok(objects) = maps.get(parent.parent()) else {
            continue;
        };
        let step = 1. / (objects.len() as f32 * (animation.layers.len() + 1) as f32);
        for (index, &child) in animation.layers.iter().enumerate() {
            if let Ok(mut transform) = transforms.get_mut(child) {
                let z = (index + 1) as f32 * step;
                if transform.translation.z != z {
                    transform.translation.z = z;
                }
            }
        }
    }
}
