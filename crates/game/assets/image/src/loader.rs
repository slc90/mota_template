use crate::ImageInfo;
use bevy::{
    image::{ImageLoaderSettings, ImageSampler},
    prelude::*,
};
use std::{io, path::PathBuf};

/// 使 Bevy 和读取图片信息的工具共用同一素材目录。
pub fn asset_plugin() -> io::Result<AssetPlugin> {
    Ok(AssetPlugin {
        file_path: mota_asset_files::root()?.to_string_lossy().into_owned(),
        meta_check: bevy::asset::AssetMetaCheck::Never,
        ..default()
    })
}

impl ImageInfo {
    /// 请求原图，同一路径由 Bevy 共享，最后一个使用者释放句柄后可卸载。
    pub fn load(self, server: &AssetServer) -> Handle<Image> {
        server
            .load_builder()
            .with_settings(|settings: &mut ImageLoaderSettings| {
                settings.sampler = ImageSampler::nearest();
            })
            .load(format!("images/{}", self.path))
    }

    /// 原图文件，用于检查目录和读取文件信息。
    pub fn file(self) -> io::Result<PathBuf> {
        Ok(mota_asset_files::root()?.join("images").join(self.path))
    }

    /// 读取文件头，图集布局和预览排版无需等待纹理解码。
    pub fn dimensions(self) -> Result<UVec2> {
        let (w, h) = image::image_dimensions(self.file()?)?;
        Ok(UVec2::new(w, h))
    }
}
