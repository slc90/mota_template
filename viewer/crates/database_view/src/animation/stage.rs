use bevy::prelude::*;
use mota_animation::{Layer, Playback, Source};
use mota_image::LoadedImages;
use viewer_widgets as ui;

struct Picture {
    image: ImageNode,
    offset: Vec2,
    size: Vec2,
}

fn resolve(layer: &Layer, loaded: &LoadedImages, images: &Assets<Image>) -> Option<Picture> {
    let (info, rect) = match layer.source {
        Source::Image(info) => (info, None),
        Source::Atlas(frame) => {
            let region = frame.region()?;
            (
                frame.atlas.image,
                Some(Rect::from_corners(
                    region.min.as_vec2(),
                    region.max.as_vec2(),
                )),
            )
        }
    };
    let handle = loaded.image(info)?;
    let image = images.get(handle)?;
    let size = layer.size.map_or_else(
        || rect.map_or_else(|| image.size().as_vec2(), |rect| rect.size()),
        |size| size.as_vec2(),
    );
    let offset = layer.offset.as_vec2() * Vec2::new(1., -1.);
    Some(Picture {
        image: ImageNode {
            image: handle.clone(),
            color: Color::WHITE.with_alpha(f32::from(layer.opacity) / 255.),
            rect,
            ..default()
        },
        offset,
        size,
    })
}

/// 让所有帧围绕同一基准点缩放，保留移动轨迹及各层的相对偏移。
pub(super) fn mount(
    c: &mut Commands,
    parent: Entity,
    playback: &Playback,
    loaded: &LoadedImages,
    images: &Assets<Image>,
) -> Option<Vec<Entity>> {
    let mut frames: Vec<Vec<Picture>> = playback
        .frames()
        .map(|(_, layers)| {
            layers
                .iter()
                .map(|layer| resolve(layer, loaded, images))
                .collect()
        })
        .collect::<Option<_>>()?;
    // 地图精灵以底边中点对齐。各帧共用基准线，改变高度时保留脚下的落点。
    let height = frames.iter().flatten().map(|p| p.size.y).fold(0., f32::max);
    for picture in frames.iter_mut().flatten() {
        picture.offset.y += (height - picture.size.y) * 0.5;
    }
    let extent = frames
        .iter()
        .flatten()
        .fold(Vec2::ONE, |size, p| size.max(p.size + 2. * p.offset.abs()));
    let outer = c
        .spawn((
            Name::new("AnimationStage"),
            ChildOf(parent),
            Node {
                height: px(210),
                min_height: px(0),
                overflow: Overflow::clip(),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(px(6)),
                ..default()
            },
            BackgroundColor(ui::PANEL),
        ))
        .id();
    let scale = (196. / extent.y).min(2.);
    let canvas = c
        .spawn((
            ChildOf(outer),
            Node {
                width: px(extent.x * scale),
                max_width: percent(100),
                max_height: percent(100),
                aspect_ratio: Some(extent.x / extent.y),
                ..default()
            },
        ))
        .id();
    let mut views = Vec::with_capacity(frames.len());
    for layers in frames {
        let frame = c
            .spawn((
                ChildOf(canvas),
                Node {
                    display: Display::None,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
            ))
            .id();
        for picture in layers {
            let origin = (picture.offset - picture.size * 0.5) / extent * 100. + Vec2::splat(50.);
            let size = picture.size / extent * 100.;
            c.spawn((
                ChildOf(frame),
                picture.image,
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    left: percent(origin.x),
                    top: percent(origin.y),
                    width: percent(size.x),
                    height: percent(size.y),
                    ..default()
                },
            ));
        }
        views.push(frame);
    }
    Some(views)
}
