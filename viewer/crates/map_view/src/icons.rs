use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    prelude::*,
};
use bevy_widgetry::icon::WidgetryIcon;

pub(super) fn register(app: &mut App) {
    embedded_asset!(app, "icons/folder.svg");
    embedded_asset!(app, "icons/map.svg");
    embedded_asset!(app, "icons/zoom_in.svg");
    embedded_asset!(app, "icons/zoom_out.svg");
    embedded_asset!(app, "icons/center.svg");
}

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Folder,
    Map,
    ZoomIn,
    ZoomOut,
    Center,
}

pub(super) fn icon(id: Icon) -> impl Scene {
    let file = match id {
        Icon::Folder => embedded_path!("icons/folder.svg"),
        Icon::Map => embedded_path!("icons/map.svg"),
        Icon::ZoomIn => embedded_path!("icons/zoom_in.svg"),
        Icon::ZoomOut => embedded_path!("icons/zoom_out.svg"),
        Icon::Center => embedded_path!("icons/center.svg"),
    };
    let path = AssetPath::from_path_buf(file).with_source("embedded");
    bsn! {
        @WidgetryIcon { @path: path, @max_size: {Some(UVec2::splat(18))} }
        Node { width: px(18), height: px(18), flex_shrink: 0.0 } Pickable::IGNORE
    }
}
