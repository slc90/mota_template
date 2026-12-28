use crate::plugin::TitleRoot;
use bevy::prelude::*;
use player_window::GameCanvas;

pub(super) fn spawn(world: &mut World) {
    let camera = world
        .resource::<GameCanvas>()
        .background_camera(Color::srgb_u8(17, 24, 48));
    let root = world.spawn((TitleRoot, camera, Visibility::default())).id();
    let mut rect = |x, y, z, width, height, color| {
        world.spawn((
            Sprite::from_color(color, Vec2::new(width, height)),
            Transform::from_xyz(x, y, z),
            ChildOf(root),
        ));
    };
    let gold = Color::srgb_u8(255, 214, 129);
    let stone = Color::srgb_u8(23, 31, 57);
    let rim = Color::srgb_u8(69, 81, 119);
    // 像素月轮与星光。
    for (row, width) in [
        7, 11, 13, 15, 17, 17, 19, 19, 19, 19, 19, 19, 19, 17, 17, 15, 13, 11, 7,
    ]
    .into_iter()
    .enumerate()
    {
        rect(0., 384. - row as f32 * 9., -4., width as f32 * 9., 9., gold);
    }
    for (x, y) in [
        (116., 228.),
        (165., 293.),
        (220., 165.),
        (285., 252.),
        (313., 89.),
        (430., 329.),
        (557., 195.),
    ] {
        for side in [-1., 1.] {
            rect(x * side, y, -3., 3., 15., gold);
            rect(x * side, y, -3., 11., 3., gold);
        }
    }
    // 城垛、塔身和亮着灯的窄窗。
    for (x, top) in [
        (-520., 94.),
        (-350., 40.),
        (-84., 160.),
        (0., 232.),
        (84., 160.),
        (350., 40.),
        (520., 94.),
    ] {
        let height = top + 480.;
        rect(x, top - height * 0.5, -2., 70., height, stone);
        rect(x, top - 5., -1., 82., 10., rim);
        for dx in [-34., 0., 34.] {
            rect(x + dx, top + 6., -1., 14., 12., rim);
        }
        for dx in [-16., 16.] {
            rect(x + dx, top - 36., -1., 6., 18., gold);
        }
    }
}
