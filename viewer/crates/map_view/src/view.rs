mod resize;

use crate::{
    display, icons, inspection, navigation, scene,
    state::{SelectedCell, SelectedMap},
};
use bevy::prelude::*;

/// 将工程提供的地图目录接到查看器，按选择加载地图。
pub struct MapViewPlugin;

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        icons::register(app);
        app.init_resource::<SelectedMap>()
            .init_resource::<SelectedCell>()
            .add_systems(
                Update,
                scene::open_selected.run_if(resource_changed::<SelectedMap>),
            );
        navigation::install(app);
        display::install(app);
        inspection::install(app);
    }
}

/// 挂载地图树、画布和详情栏，并打开目录中的第一张地图。
pub fn mount(world: &mut World, parent: Entity) -> Result {
    let catalog = navigation::build(world)?;
    let image = display::spawn(world);
    let browser = world.spawn_scene(bsn! {
        Name("MapBrowser")
        Node {width: percent(100), height: percent(100)}
        Children [
            @navigation::sidebar(catalog.source)
            --
            @display::content(image)
            --
            Name("Details")
            Node {width: px(resize::MIN_WIDTH), min_width: px(resize::MIN_WIDTH), flex_shrink: 0.}
            BackgroundColor(Color::srgb_u8(28, 33, 44))
            Children [
                @resize::handle()
                --
                @inspection::content()
            ]
        ]
    })?.id();
    world.entity_mut(parent).add_child(browser);
    navigation::select_first(world, catalog)
}
