use crate::{AtlasInfo, AtlasLayout};
use bevy::prelude::*;
use mota_image::{LoadImages, LoadedImages};
use std::collections::HashMap;

/// 注册工程数据库提供的布局，放在图片加载之后、场景创建之前。
pub struct AtlasPlugin(pub &'static [AtlasInfo]);

/// 在 Startup 中创建使用图集的场景时，排在此集合之后。
#[derive(SystemSet, Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct LoadAtlases;

#[derive(Resource, Default)]
pub(crate) struct Layouts(HashMap<(&'static str, AtlasLayout), Handle<TextureAtlasLayout>>);

impl Layouts {
    pub fn get(&self, atlas: AtlasInfo) -> Option<&Handle<TextureAtlasLayout>> {
        self.0.get(&(atlas.image.image.path, atlas.layout))
    }
}

#[derive(Resource)]
struct Catalog(&'static [AtlasInfo]);

impl Plugin for AtlasPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(Catalog(self.0))
            .init_resource::<Layouts>()
            .add_systems(Startup, prepare.in_set(LoadAtlases).after(LoadImages));
    }
}

fn prepare(
    catalog: Res<Catalog>,
    loaded: Res<LoadedImages>,
    images: Res<Assets<Image>>,
    mut assets: ResMut<Assets<TextureAtlasLayout>>,
    mut layouts: ResMut<Layouts>,
) {
    for &atlas in catalog.0 {
        let path = atlas.image.image.path;
        let grid = atlas.layout;
        let Some(image) = loaded
            .image(atlas.image)
            .and_then(|handle| images.get(handle))
        else {
            tracing::error!(asset_id = path, ?grid, "图集原图未加载");
            continue;
        };
        if grid.frame_width.checked_mul(grid.columns) != Some(image.width())
            || grid.frame_height.checked_mul(grid.rows) != Some(image.height())
        {
            tracing::error!(asset_id = path, ?grid, size = ?image.size(), "图集切分未能覆盖原图");
            continue;
        }
        layouts.0.entry((path, grid)).or_insert_with(|| {
            assets.add(TextureAtlasLayout::from_grid(
                UVec2::new(grid.frame_width, grid.frame_height),
                grid.columns,
                grid.rows,
                None,
                None,
            ))
        });
    }
}
