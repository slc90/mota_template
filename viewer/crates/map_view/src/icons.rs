use bevy::{
    asset::{AssetPath, embedded_asset, embedded_path},
    prelude::*,
};
use bevy_widgetry::icon::WidgetryIcon;

pub(super) fn register(app: &mut App) {
    embedded_asset!(app, "icons/folder.svg");
    embedded_asset!(app, "icons/map.svg");
}

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Folder,
    Map,
}

pub(super) fn icon(id: Icon) -> impl Scene {
    let file = match id {
        Icon::Folder => embedded_path!("icons/folder.svg"),
        Icon::Map => embedded_path!("icons/map.svg"),
    };
    let path = AssetPath::from_path_buf(file).with_source("embedded");
    bsn! {
        @WidgetryIcon { @path: path, @max_size: {Some(UVec2::splat(18))} }
        Node { width: px(18), height: px(18), flex_shrink: 0.0 } Pickable::IGNORE
    }
}
