mod camera;
mod controls;
mod selection;

use crate::{scene, state::OpenMap};
use bevy::prelude::*;
use mota_map_render::MapRenderPlugin;

pub(super) use camera::spawn;

#[derive(Component)]
pub(crate) struct Canvas;

pub(super) fn install(app: &mut App) {
    app.add_plugins(MapRenderPlugin)
        .init_resource::<camera::View>()
        .add_systems(
            Update,
            (
                camera::open.run_if(resource_exists_and_changed::<OpenMap>),
                controls::sync_label,
            )
                .chain()
                .after(scene::open_selected),
        )
        .add_systems(
            PostUpdate,
            (
                camera::sync.before(bevy::camera::CameraUpdateSystems),
                selection::sync_outline.before(bevy::ui::UiSystems::Layout),
            ),
        );
}

pub(super) fn content(image: Handle<Image>) -> impl Scene {
    bsn! {
        template(|_| Ok(Canvas))
        Name("MapCanvas")
        on(camera::pan)
        on(camera::zoom)
        on(selection::click)
        Node { flex_grow: 1.0, min_width: px(0), overflow: Overflow::clip() }
        Children [
            template(move |_| Ok(ImageNode::new(image.clone())))
            Node { position_type: PositionType::Absolute, width: percent(100), height: percent(100) }
            Pickable::IGNORE
            --
            @selection::outline()
            --
            @controls::toolbar()
        ]
    }
}
