use crate::{camera, controls, icons, scene, tree};
use bevy::prelude::*;
use bevy_widgetry::tree::WidgetryTreePlugin;
use mota_map_render::MapRenderPlugin;

/// 将工程提供的地图目录接到查看器，按选择加载地图。
pub struct MapViewPlugin;

impl Plugin for MapViewPlugin {
    fn build(&self, app: &mut App) {
        icons::register(app);
        app.add_plugins((MapRenderPlugin, WidgetryTreePlugin))
            .init_resource::<camera::View>()
            .init_resource::<tree::SelectedMap>()
            .add_systems(
                Update,
                (
                    scene::open_selected.run_if(resource_changed::<tree::SelectedMap>),
                    controls::sync_label,
                )
                    .chain(),
            )
            .add_systems(
                PostUpdate,
                camera::sync.before(bevy::camera::CameraUpdateSystems),
            );
        tree::install(app);
    }
}

/// 将地图树和画布挂到指定的 UI 容器中，并打开目录中的第一张地图。
pub fn mount(world: &mut World, parent: Entity) -> Result {
    let image = camera::spawn(world);
    let catalog = tree::build(world)?;
    let browser = world.spawn_scene(bsn! {
        Name("MapBrowser")
        Node {width: percent(100), height: percent(100)}
        Children [
            @tree::sidebar(catalog.source)
            --
            template(|_| Ok(camera::Canvas))
            Name("MapCanvas")
            on(camera::pan)
            on(camera::zoom)
            Node { flex_grow: 1.0, min_width: px(0), overflow: Overflow::clip() }
            Children [
                template(move |_| Ok(ImageNode::new(image.clone())))
                Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100) }
                Pickable::IGNORE
                --
                @controls::toolbar()
            ]
        ]
    })?.id();
    world.entity_mut(parent).add_child(browser);
    tree::select_first(world, catalog)
}
