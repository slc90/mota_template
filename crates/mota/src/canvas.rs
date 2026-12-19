//! Pixel desktop independent of the game's rules, project format and BRP endpoints.
use crate::paint::{Art, H, W};
use bevy::{
    app::ScheduleRunnerPlugin,
    asset::RenderAssetUsages,
    audio::Volume,
    ecs::component::Mutable,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::{WindowResolution, WindowTheme},
    winit::{UpdateMode, WinitSettings},
};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
    time::Duration,
};

mod controls;

/// Implement on a normal mutable Bevy resource. Audio IDs omit `audio/` and the extension.
pub trait Desktop: Resource<Mutability = Mutable> {
    /// Reset the canvas and draw all pixels and hit regions. Tick rate: `fps()` Hz.
    fn draw(&self, a: &mut Art, tick: usize);
    fn input(&mut self, cmd: &str);
    /// A one-shot shortcut takes precedence over the built-in bindings.
    fn key(&self, _code: KeyCode) -> Option<&'static str> {
        None
    }
    /// Initial window size in multiples of the native canvas size.
    fn zoom(&self) -> u32 {
        1
    }
    /// Use whole-pixel scaling whenever the window can fit the canvas.
    fn pixel_perfect(&self) -> bool {
        false
    }
    fn fps(&self) -> u32 {
        12
    }
    fn update(&mut self, dt: f32);
    fn music(&self) -> &str;
    /// Take the pending one-shot, or return an empty string.
    fn cue(&mut self) -> String;
    fn quitting(&self) -> bool;
    fn dropped(&mut self, path: &Path);
    fn scrub(&mut self, _point: (i32, i32)) -> bool {
        false
    }
}

/// `root` is the asset directory. The caller supplies D and, for windowed use, Art.
pub fn install<D: Desktop>(
    app: &mut App,
    title: String,
    root: &Path,
    hidden: bool,
    silent: bool,
    headless: bool,
) {
    if headless {
        app.add_plugins(
            MinimalPlugins.set(ScheduleRunnerPlugin::run_loop(Duration::from_millis(16))),
        );
    } else {
        let dimensions = app
            .world()
            .get_resource::<Art>()
            .map_or((W, H), Art::dimensions);
        let zoom = app.world().get_resource::<D>().map_or(1, D::zoom);
        let size = initial_size(dimensions, zoom);
        let mut plugins = DefaultPlugins
            .set(WindowPlugin {
                primary_window: Some(Window {
                    title,
                    resolution: WindowResolution::new(size.x, size.y)
                        .with_scale_factor_override(1.),
                    visible: !hidden,
                    focused: !hidden,
                    window_theme: Some(WindowTheme::Dark),
                    ..default()
                }),
                ..default()
            })
            .set(AssetPlugin {
                file_path: root.to_string_lossy().into_owned(),
                ..default()
            });
        if silent || hidden || !root.join("audio").is_dir() {
            plugins = plugins.disable::<bevy::audio::AudioPlugin>();
        } else {
            app.insert_resource(Mixer {
                root: root.to_owned(),
                ..default()
            });
        }
        app.add_plugins(plugins)
            .insert_resource(ClearColor(Color::srgb(0.02, 0.04, 0.07)))
            .add_systems(Startup, setup::<D>)
            .add_systems(Update, controls::read::<D>.before(advance::<D>))
            .add_systems(Update, upload::<D>.after(draw::<D>));
    }
    app.add_systems(Update, (advance::<D>, draw::<D>).chain());
}

fn advance<D: Desktop>(
    mut game: ResMut<D>,
    time: Res<Time>,
    mut exit: MessageWriter<AppExit>,
    mut commands: Commands,
    assets: Option<Res<AssetServer>>,
    mixer: Option<ResMut<Mixer>>,
) {
    game.update(time.delta_secs());
    if game.quitting() {
        exit.write(AppExit::Success);
        return;
    }
    let cue = game.cue();
    if let (Some(assets), Some(mut mixer)) = (assets, mixer) {
        mixer.play(&mut commands, &assets, game.music(), &cue);
    }
}

#[derive(Resource)]
struct Canvas(Handle<Image>);
#[derive(Component)]
struct Screen;

fn initial_size((width, height): (i32, i32), zoom: u32) -> UVec2 {
    let zoom = zoom.max(1);
    UVec2::new(
        (width as u32).saturating_mul(zoom),
        (height as u32).saturating_mul(zoom),
    )
}

fn setup<D: Desktop>(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    art: Res<Art>,
    game: Res<D>,
    mut window: Single<&mut Window>,
    mut settings: ResMut<WinitSettings>,
) {
    // Some callers insert the game resource after `install`.
    let size = initial_size(art.dimensions(), game.zoom());
    if window.physical_size() != size {
        window.resolution.set_physical_resolution(size.x, size.y);
    }
    let period = Duration::from_secs_f64(1. / game.fps().max(1) as f64);
    settings.focused_mode = UpdateMode::reactive_low_power(period.min(Duration::from_millis(32)));
    settings.unfocused_mode = UpdateMode::reactive_low_power(Duration::from_millis(50));
    let (width, height) = art.dimensions();
    commands.spawn(Camera2d);
    let mut image = Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        art.pixels.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::MAIN_WORLD | RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = bevy::image::ImageSampler::nearest();
    let handle = images.add(image);
    commands.spawn((Sprite::from_image(handle.clone()), Screen));
    commands.insert_resource(Canvas(handle));
}

struct Viewport {
    scale: f32,
    origin: Vec2,
    translation: Vec3,
}

// One transform for both rendering and picking. The window's DPI override is 1.
fn viewport(window: Vec2, (width, height): (i32, i32), pixel_perfect: bool) -> Viewport {
    let size = Vec2::new(width as f32, height as f32);
    let fit = (window / size).min_element().max(f32::EPSILON);
    let snap = pixel_perfect && fit >= 1.;
    let scale = if snap { fit.floor() } else { fit };
    let padding = (window - size * scale) * 0.5;
    // Odd spare pixels go on the right/bottom, not half a pixel on each side.
    let origin = if snap { padding.floor() } else { padding };
    let delta = origin - padding;
    Viewport {
        scale,
        origin,
        translation: Vec3::new(delta.x, -delta.y, 0.),
    }
}

fn draw<D: Desktop>(
    game: Res<D>,
    art: Option<ResMut<Art>>,
    time: Res<Time>,
    mut last: Local<Option<usize>>,
) {
    let Some(mut art) = art else {
        return;
    };
    let tick = (time.elapsed_secs_f64() * game.fps().max(1) as f64) as usize;
    if *last != Some(tick) || art.is_changed() {
        game.draw(&mut art, tick);
        *last = Some(tick);
    }
}

fn upload<D: Desktop>(
    w: Single<&Window>,
    mut screen: Single<&mut Transform, With<Screen>>,
    canvas: Res<Canvas>,
    mut images: ResMut<Assets<Image>>,
    art: Res<Art>,
    game: Res<D>,
) {
    let view = viewport(w.size(), art.dimensions(), game.pixel_perfect());
    if screen.scale.x != view.scale || screen.translation != view.translation {
        screen.scale = Vec3::splat(view.scale);
        screen.translation = view.translation;
    }
    if art.is_changed()
        && let Some(mut image) = images.get_mut(&canvas.0)
        && let Some(pixels) = image.data.as_mut()
    {
        pixels.copy_from_slice(&art.pixels);
    }
}

#[derive(Resource, Default)]
struct Mixer {
    root: PathBuf,
    track: String,
    voice: Option<Entity>,
    clips: HashMap<String, Handle<AudioSource>>,
}

impl Mixer {
    fn clip(&mut self, assets: &AssetServer, id: &str) -> Option<Handle<AudioSource>> {
        if id.is_empty() || matches!(id, "." | "..") || id.contains(['/', '\\', ':', '#', '\0']) {
            return None;
        }
        if let Some(clip) = self.clips.get(id) {
            return Some(clip.clone());
        }
        let path = ["wav", "mp3"]
            .into_iter()
            .map(|ext| format!("audio/{id}.{ext}"))
            .find(|path| self.root.join(path).is_file())?;
        let clip = assets.load(path);
        self.clips.insert(id.into(), clip.clone());
        Some(clip)
    }

    fn play(&mut self, commands: &mut Commands, assets: &AssetServer, music: &str, cue: &str) {
        if self.track != music {
            if let Some(entity) = self.voice.take() {
                commands.entity(entity).try_despawn();
            }
            if let Some(clip) = self.clip(assets, music) {
                self.voice = Some(
                    commands
                        .spawn((
                            AudioPlayer::new(clip),
                            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.36)),
                        ))
                        .id(),
                );
            }
            music.clone_into(&mut self.track);
        }
        if let Some(clip) = self.clip(assets, cue) {
            let volume = match cue {
                "step" => 0.42,
                "win" => 0.75,
                _ => 0.65,
            };
            commands.spawn((
                AudioPlayer::new(clip),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(volume)),
            ));
        }
    }
}
