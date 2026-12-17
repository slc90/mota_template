use crate::{
    controls::{Page, View},
    paint::*,
    rules::{Rules, State},
    shell::{self, Stage},
    studio::Studio,
    tape::Tape,
    world::Project,
};
use bevy::{
    asset::RenderAssetUsages,
    audio::Volume,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::{WindowResolution, WindowTheme},
};
#[derive(Resource)]
struct Canvas(Handle<Image>);
#[derive(Component)]
struct Screen;
pub fn install<S: State>(app: &mut App, p: &Project, studio: bool, hidden: bool, silent: bool) {
    let title = if studio {
        format!("Studio    /    {}", p.title)
    } else {
        p.title.clone()
    };
    let mut plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(Window {
                title,
                resolution: WindowResolution::new(1280, 800).with_scale_factor_override(1.),
                visible: !hidden,
                focused: !hidden,
                window_theme: Some(WindowTheme::Dark),
                ..default()
            }),
            ..default()
        })
        .set(AssetPlugin {
            file_path: p.root.to_string_lossy().into_owned(),
            ..default()
        });
    if silent {
        plugins = plugins.disable::<bevy::audio::AudioPlugin>()
    }
    app.add_plugins(plugins)
        .insert_resource(ClearColor(Color::srgb(0.02, 0.04, 0.07)))
        .add_systems(Startup, setup)
        .add_systems(Update, crate::feedback::advance::<S>.in_set(Stage::Animate))
        .add_systems(Update, controls.in_set(Stage::Input))
        .add_systems(Update, present::<S>.in_set(Stage::Present));
    if hidden {
        app.insert_resource(bevy::winit::WinitSettings::continuous());
    }
    if !silent {
        app.add_plugins(sound::<S>);
    }
}
fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>, art: Res<Art>) {
    commands.spawn(Camera2d);

    let mut image = Image::new(
        Extent3d {
            width: W as u32,
            height: H as u32,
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

fn scale(window: &Window) -> f32 {
    (window.width() / W as f32)
        .min(window.height() / H as f32)
        .max(0.01)
}
fn pointer(w: &Window) -> (i32, i32) {
    let Some(m) = w.cursor_position() else {
        return (-1, -1);
    };
    let p = (m - Vec2::new(w.width(), w.height()) * 0.5) / scale(w)
        + Vec2::new(W as f32, H as f32) * 0.5;
    (p.x.floor() as i32, p.y.floor() as i32)
}

fn controls(
    window: Single<&Window>,
    mut art: ResMut<Art>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    actor: Single<(&mut View, &mut shell::Input, Option<&Studio>)>,
    mut repeat: Local<(String, f32)>,
) {
    use KeyCode::*;
    let (mut v, mut input, studio) = actor.into_inner();
    let point = pointer(&window);
    if point != art.pointer {
        art.pointer = point;
        if studio.is_none()
            && let Some(i) = art
                .hit(point)
                .and_then(|s| s.parse::<usize>().ok())
                .and_then(|i| i.checked_sub(1))
            && i < v.options.len()
        {
            v.cursor = i
        }
    }
    if v.page == Page::Time
        && mouse.pressed(MouseButton::Left)
        && let Some(cmd) = art.hit(point)
        && cmd.starts_with("seek:")
    {
        input.0 = Some(cmd);
        return;
    }
    if mouse.just_pressed(MouseButton::Left) {
        input.0 = art.hit(point);
        return;
    }
    if mouse.just_pressed(MouseButton::Right) {
        input.0 = Some("back".into());
        return;
    }
    for (k, cmd) in [
        (Escape, "back"),
        (Enter, if v.page == Page::Time { "fork" } else { "ok" }),
        (Space, "ok"),
        (Tab, "tab"),
        (Home, "home"),
        (End, "end"),
        (F5, "save"),
        (F9, "load"),
        (F1, "help"),
        (KeyX, "book"),
        (KeyB, "bag"),
        (KeyG, "fly"),
        (KeyV, "details"),
        (KeyL, "loss"),
        (KeyU, "undo"),
        (KeyZ, "undo"),
        (KeyY, "redo"),
        (KeyT, "time"),
        (KeyP, "record"),
        (KeyH, "help"),
        (KeyM, "mute"),
        (KeyR, "reload"),
        (Digit1, "1"),
        (Digit2, "2"),
        (Digit3, "3"),
        (Digit4, "4"),
        (Digit5, "5"),
        (Digit6, "6"),
        (Digit7, "7"),
        (Digit8, "8"),
        (Digit9, "9"),
    ] {
        if keys.just_pressed(k) {
            input.0 = Some(cmd.into());
            repeat.0.clear();
            return;
        }
    }
    let now = time.elapsed_secs();
    for (k, cmd) in [
        (ArrowUp, "up"),
        (ArrowDown, "down"),
        (ArrowLeft, "left"),
        (ArrowRight, "right"),
        (KeyW, "up"),
        (KeyA, "left"),
        (KeyS, "down"),
        (KeyD, "right"),
    ] {
        if keys.just_pressed(k) {
            input.0 = Some(cmd.into());
            *repeat = (cmd.into(), now + 0.26);
            return;
        }
        if keys.pressed(k) && cmd == repeat.0 && now >= repeat.1 {
            if v.page == Page::Play && v.cue == "step" {
                input.0 = Some(cmd.into());
                repeat.1 = now + 0.097
            } else {
                repeat.0.clear()
            }
            return;
        }
    }
}
fn present<S: State>(
    w: Single<&Window>,
    mut screen: Single<&mut Transform, With<Screen>>,
    canvas: Res<Canvas>,
    mut images: ResMut<Assets<Image>>,
    mut art: ResMut<Art>,
    time: Res<Time>,
    p: Res<Project>,
    b: Res<Rules<S>>,
    actor: Single<(&Tape<S>, &View, Option<&Studio>)>,
    mut prev: Local<(u64, usize, (i32, i32))>,
) {
    let (t, v, u) = actor.into_inner();
    let ratio = scale(&w);
    if screen.scale.x != ratio {
        screen.scale = Vec3::splat(ratio)
    }
    let tick = (time.elapsed_secs_f64() * 12.) as usize;
    let key = (
        v.revision + 1,
        if v.pose.is_some() {
            usize::MAX - (time.elapsed_secs_f64() * 48.) as usize
        } else {
            tick
        },
        art.pointer,
    );
    if key == *prev {
        return;
    }
    *prev = key;
    shell::draw(&mut art, tick, &p, &b, t, v, u);
    if let Some(mut im) = images.get_mut(&canvas.0) {
        im.data.as_mut().unwrap().copy_from_slice(&art.pixels);
    }
}
#[derive(Default)]
struct Mix {
    music: String,
    voice: Option<Entity>,
    last: u64,
}
pub fn sound<S: State>(app: &mut App) {
    app.add_systems(Update, mix::<S>.in_set(Stage::Present));
}
fn mix<S: State>(
    mut commands: Commands,
    assets: Res<AssetServer>,
    p: Res<Project>,
    actor: Single<(&Tape<S>, &View, Option<&Studio>)>,
    mut mix: Local<Mix>,
) {
    let (t, v, u) = actor.into_inner();
    let r = &t.nodes[v.node].state.run;
    let id = if v.muted {
        ""
    } else if let Some(u) = u {
        &u.preview
    } else if matches!(v.page, Page::Title | Page::Confirm) {
        &p.title_music
    } else if r.end.is_some() {
        &p.ending_music
    } else {
        &p.maps[r.floor].bgm
    };
    if mix.music != id {
        if let Some(e) = mix.voice.take() {
            commands.entity(e).try_despawn();
        }
        if !id.is_empty() && p.root.join(format!("audio/{id}.wav")).is_file() {
            mix.voice = Some(
                commands
                    .spawn((
                        AudioPlayer::new(assets.load(format!("audio/{id}.wav"))),
                        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.36)),
                    ))
                    .id(),
            );
        }
        mix.music = id.to_string();
    }
    if mix.last != v.revision {
        mix.last = v.revision;
        if !v.muted
            && !v.cue.is_empty()
            && p.root.join(format!("audio/{}.wav", v.cue)).is_file()
            && !(v.page == Page::Time && v.speed > 2.)
        {
            commands.spawn((
                AudioPlayer::new(assets.load(format!("audio/{}.wav", v.cue))),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(0.55)),
            ));
        }
    }
}
