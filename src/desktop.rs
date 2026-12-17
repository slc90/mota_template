use crate::{
    art::*,
    game::{Game, Page},
};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::{WindowResolution, WindowTheme},
};

#[derive(Resource)]
struct Canvas(Handle<Image>);
#[derive(Component)]
struct Screen;

pub fn install(app: &mut App, hidden: bool, silent: bool) {
    let game = app.world().resource::<Game>();
    let name = if game.studio {
        format!("工程查看器 · {}", game.tower.project.title)
    } else {
        game.tower.book.title.clone()
    };
    let dir = std::env::current_dir().unwrap().join(game.asset_root());
    let mut plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(Window {
                title: format!("{name}  ·  DUSKBELL"),
                resolution: WindowResolution::new(1280, 800).with_scale_factor_override(1.),
                visible: !hidden,
                focused: !hidden,
                window_theme: Some(WindowTheme::Dark),
                ..default()
            }),
            ..default()
        })
        .set(AssetPlugin {
            file_path: dir.to_string_lossy().into_owned(),
            ..default()
        });
    if silent {
        plugins = plugins.disable::<bevy::audio::AudioPlugin>();
    }
    app.add_plugins(plugins)
        .insert_resource(ClearColor(Color::srgb(0.035, 0.038, 0.08)))
        .add_systems(Startup, setup)
        .add_systems(Update, (files, controls, present).chain());
    if hidden {
        app.insert_resource(bevy::winit::WinitSettings::continuous());
    }
}
fn files(
    mut files: MessageReader<bevy::window::FileDragAndDrop>,
    mut g: ResMut<Game>,
    mut window: Single<&mut Window>,
) {
    if g.studio {
        for dropped in files.read() {
            if let bevy::window::FileDragAndDrop::DroppedFile { path_buf, .. } = dropped {
                if let Err(e) = g.open_file(path_buf) {
                    g.notice = e;
                    g.revision += 1;
                }
            }
        }
    } else if g.is_changed() {
        let name = format!("{}  ·  DUSKBELL", g.tower.book.title);
        if window.title != name {
            window.title = name;
        }
    }
}
fn setup(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    mut art: ResMut<Art>,
    g: Res<Game>,
) {
    commands.spawn(Camera2d);
    art.paint(&g, 0);
    let image = Image::new(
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
    mut g: ResMut<Game>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut repeat: Local<(String, f32)>,
) {
    use KeyCode::*;
    let pos = pointer(&window);
    if pos != art.pointer {
        let old_cell = crate::board::cell(art.pointer);
        let before = art.hit(art.pointer);
        let after = art.hit(pos);
        art.pointer = pos;
        // Numbered entries share one selection between the mouse and keyboard.
        let option = after
            .as_deref()
            .and_then(|s| s.parse::<usize>().ok())
            .and_then(|n| n.checked_sub(1));
        if (g.time.player.is_some() && (crate::board::cell(pos) != old_cell))
            || before != after
            || option.is_some_and(|n| n != g.cursor)
        {
            if let Some(n) = option {
                g.cursor = n;
            }
            g.revision += 1;
            g.cue = "";
            g.extra_cue.clear();
        }
    }
    if let Some(p) = &g.time.player
        && !p.confirm
        && mouse.pressed(MouseButton::Left)
        && (764..800).contains(&pos.1)
        && (150..1067).contains(&pos.0)
    {
        let at = ((pos.0 - 166).clamp(0, 885) as usize * (p.route.len() - 1) + 442) / 885;
        if at != p.pos || p.playing {
            g.act(&format!("seek:{at}"));
        }
        return;
    }
    if mouse.just_pressed(MouseButton::Left) {
        if let Some(action) = art.hit(pos) {
            g.act(&action);
        }
        return;
    }
    if mouse.just_pressed(MouseButton::Right) {
        g.act("back");
        return;
    }
    if g.time.player.is_some() {
        repeat.0.clear();
        if keys.just_pressed(Space) {
            g.act("toggle");
            return;
        }
    }
    if g.page == Page::View {
        for (key, cmd) in [
            (KeyC, "copy"),
            (KeyV, "paste"),
            (KeyE, "export"),
            (Delete, "clear"),
        ] {
            if keys.just_pressed(key) {
                g.act(cmd);
                return;
            }
        }
    }
    for (key, cmd) in [
        (Escape, "back"),
        (Enter, "ok"),
        (Space, "ok"),
        (KeyX, "book"),
        (KeyC, "ok"),
        (KeyG, "fly"),
        (KeyE, "eat"),
        (KeyU, "undo"),
        (Backspace, "undo"),
        (KeyY, "redo"),
        (KeyL, "loss"),
        (KeyT, "time"),
        (KeyP, "record"),
        (Tab, "tab"),
        (Home, "home"),
        (End, "end"),
        (KeyB, "book"),
        (KeyF, "fly"),
        (KeyM, "mute"),
        (KeyH, "eat"),
        (KeyZ, "undo"),
        (KeyV, "details"),
        (KeyR, "reload"),
        (F1, "guide"),
        (F2, "view"),
        (F5, "save"),
        (F9, "load"),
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
        if keys.just_pressed(key) {
            g.act(cmd);
            return;
        }
    }
    let dirs = [
        (ArrowUp, "up"),
        (ArrowDown, "down"),
        (ArrowLeft, "left"),
        (ArrowRight, "right"),
        (KeyW, "up"),
        (KeyA, "left"),
        (KeyS, "down"),
        (KeyD, "right"),
    ];
    let now = time.elapsed_secs();
    for (key, cmd) in dirs {
        if keys.just_pressed(key) {
            let floor = g.run.floor;
            let moved = g.act(cmd);
            if g.page == Page::Play
                && g.time.player.is_none()
                && moved
                && floor == g.run.floor
                && g.cue == "step"
            {
                *repeat = (cmd.into(), now + 0.29)
            } else {
                repeat.0.clear()
            }
            return;
        }
    }
    if !repeat.0.is_empty() && now >= repeat.1 {
        // Hold to traverse empty tiles, never auto-spend keys or HP.
        let (x, y) = crate::data::xy(g.run.pos);
        let next = match repeat.0.as_str() {
            "up" => (x, y.wrapping_sub(1)),
            "down" => (x, y + 1),
            "left" => (x.wrapping_sub(1), y),
            _ => (x + 1, y),
        };
        if g.page == Page::Play
            && dirs
                .iter()
                .any(|(key, cmd)| *cmd == repeat.0 && keys.pressed(*key))
            && crate::data::index(next.0, next.1).is_some_and(|i| {
                g.run.grid()[i] == '.'
                    && g.tower.harm(&g.run, i) == 0
                    && !g.room().events.contains_key(&crate::run::coord(i))
            })
        {
            g.act(&repeat.0);
            repeat.1 = now + 0.11;
        } else {
            repeat.0.clear()
        }
    }
}
fn present(
    w: Single<&Window>,
    mut screen: Single<&mut Transform, With<Screen>>,
    canvas: Res<Canvas>,
    mut images: ResMut<Assets<Image>>,
    mut art: ResMut<Art>,
    g: Res<Game>,
    time: Res<Time>,
    mut prev: Local<(u64, usize)>,
) {
    let ratio = scale(&w);
    if screen.scale.x != ratio {
        screen.scale = Vec3::splat(ratio);
    }
    let tick = (time.elapsed_secs_f64() * 8.0) as usize;
    let key = (
        g.revision,
        if matches!(g.page, Page::Title | Page::End) {
            tick
        } else {
            tick / 3
        },
    );
    let changed = key.0 != prev.0;
    if !art.fx.advance(&g, time.elapsed_secs(), changed) && key == *prev {
        return;
    }
    *prev = key;
    art.paint(&g, tick);
    if let Some(mut im) = images.get_mut(&canvas.0) {
        im.data.as_mut().unwrap().copy_from_slice(&art.pixels);
    }
}
