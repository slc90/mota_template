use crate::art::{Frame, H, W};
use bevy::{
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    text::FontSize,
};
use mota_cutscene::{Content, Scenery, Stage, progress};
use mota_image::LoadedImages;
use player_window::GameCanvas;

#[derive(Component)]
pub(super) struct ProjectionRoot;

#[derive(Default)]
pub(super) struct Display {
    clip: Option<&'static mota_cutscene::Clip>,
    picture: Handle<Image>,
    layers: Vec<(Entity, Option<Entity>)>,
}

fn surface() -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

pub(super) fn display(
    stage: Res<Stage>,
    mut state: Local<Display>,
    mut images: ResMut<Assets<Image>>,
    canvas: Res<GameCanvas>,
    loaded: Res<LoadedImages>,
    hero: Query<&mota_grid::GridPosition, With<mota_characters::Hero>>,
    camera: Single<&Transform, With<player_map_scene::MapCamera>>,
    cell: Res<mota_map_render::CellSize>,
    roots: Query<Entity, With<ProjectionRoot>>,
    mut commands: Commands,
) -> Result {
    if !stage.is_changed() {
        return Ok(());
    }
    let changed = state.clip.map(std::ptr::from_ref) != stage.clip().map(std::ptr::from_ref);
    if changed {
        for root in &roots {
            commands.entity(root).despawn();
        }
        state.layers.clear();
        state.clip = stage.clip();
    }
    let Some(clip) = stage.clip() else {
        return Ok(());
    };
    let t = stage.elapsed;
    if changed {
        if state.picture == Handle::default() {
            state.picture = images.add(surface())
        }
        let root = commands
            .spawn((
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Name::new(clip.name),
                ProjectionRoot,
                ImageNode::new(state.picture.clone()),
                Pickable::IGNORE,
                ChildOf(canvas.root),
                ZIndex(2),
            ))
            .id();
        for layer in clip.layers {
            let mut node = commands.spawn((
                ChildOf(root),
                Pickable::IGNORE,
                Node {
                    position_type: PositionType::Absolute,
                    width: px(layer.size.x),
                    height: px(layer.size.y),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
            ));
            let id = node.id();
            let label = match layer.content {
                Content::Caption(text, size) => {
                    let parent = node.id();
                    Some(
                        commands
                            .spawn((
                                ChildOf(parent),
                                Text::new(text),
                                TextFont {
                                    font_size: FontSize::Px(size),
                                    ..default()
                                },
                                TextLayout::justify(Justify::Center),
                                TextColor(Color::srgb_u8(255, 228, 168)),
                                Pickable::IGNORE,
                            ))
                            .id(),
                    )
                }
                Content::Picture(info) => {
                    let handle = loaded
                        .image(info)
                        .ok_or_else(|| format!("找不到过场图片「{}」", info.name))?;
                    node.insert(ImageNode::new(handle.clone()));
                    None
                }
            };
            state.layers.push((id, label));
        }
    }
    let mut image = images.get_mut(&state.picture).ok_or("过场画布不存在")?;
    let mut frame = Frame(image.data.as_deref_mut().ok_or("过场画布没有像素数据")?);
    match clip.scenery {
        Scenery::Belfry => frame.dawn(t, clip.duration, true),
        Scenery::Road => frame.dawn(t, clip.duration, false),
        Scenery::Night => frame.night(t, clip.duration),
        Scenery::Altar { rising } => {
            let hero = hero.single()?;
            let offset = Vec2::new(hero.x as f32 + 0.5, hero.y as f32 + 0.5)
                - camera.translation.truncate() / cell.0;
            let xy = (Vec2::new(200., 120.) + offset * Vec2::new(16., -16.))
                .round()
                .as_ivec2();
            frame.altar(xy.x, xy.y, t, rising);
        }
        Scenery::Map => frame.0.fill(0),
        Scenery::Solid(color) => frame.fill(color),
        Scenery::Black(fade) => {
            let a = progress(t, 0., fade.out) - progress(t, fade.out + fade.hold, fade.reveal);
            frame.fill(Color::BLACK.with_alpha(a));
        }
    }
    for (&(id, label), layer) in state.layers.iter().zip(clip.layers) {
        let time = t - layer.start;
        let alpha = progress(time, 0., layer.fade.x)
            * (1. - progress(time, layer.duration - layer.fade.y, layer.fade.y));
        let point = layer
            .from
            .lerp(layer.to, progress(time, 0., layer.duration));
        commands
            .entity(id)
            .entry::<Node>()
            .and_modify(move |mut node| {
                node.left = px(point.x);
                node.top = px(point.y);
            });
        if let Some(text) = label {
            commands
                .entity(text)
                .insert(TextColor(Color::srgb_u8(255, 228, 168).with_alpha(alpha)));
        } else {
            commands
                .entity(id)
                .entry::<ImageNode>()
                .and_modify(move |mut node| {
                    node.color.set_alpha(alpha);
                });
        }
    }
    Ok(())
}
