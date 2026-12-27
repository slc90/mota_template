use crate::{ImageGroup, ImageInfo};
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};
use std::{collections::HashMap, path::Path};

/// 从工程注册的图片树加载嵌入素材，依赖 Bevy 的图片资源。
pub struct ImagePlugin;

impl Plugin for ImagePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ImageGroup>()
            .init_resource::<LoadedImages>()
            .add_systems(Startup, load_images.in_set(LoadImages));
    }
}

/// 在 Startup 中需要使用图片的系统应排在这个集合之后。
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct LoadImages;

/// 素材预览和对象场景共用的原图句柄。
#[derive(Resource, Default)]
pub struct LoadedImages(HashMap<&'static str, Handle<Image>>);

impl LoadedImages {
    /// 从工程图片定义取出原图，未登记或解码失败时返回 `None`。
    pub fn image(&self, info: ImageInfo) -> Option<&Handle<Image>> {
        self.0.get(info.image.path)
    }
}

fn load_images(
    root: Res<ImageGroup>,
    mut loaded: ResMut<LoadedImages>,
    mut images: ResMut<Assets<Image>>,
) {
    for info in root.items() {
        let source = info.image;
        let path = source.path;
        if loaded.0.contains_key(path) {
            continue;
        }
        let extension = Path::new(path)
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or_default();
        match Image::from_buffer(
            source.bytes,
            ImageType::Extension(extension),
            CompressedImageFormats::NONE,
            true,
            ImageSampler::nearest(),
            default(),
        ) {
            Ok(image) => {
                loaded.0.insert(path, images.add(image));
            }
            Err(error) => tracing::error!(asset_id = path, %error, "无法加载图片"),
        }
    }
}
