use crate::{AtlasInfo, AtlasLayout, EmbeddedImage, ImageEntry, ImageGroup};
use bevy::{
    image::{CompressedImageFormats, ImageSampler, ImageType},
    prelude::*,
};
use std::{collections::HashMap, path::Path};

/// 从工程注册的图片树加载嵌入素材，依赖 Bevy 的图片和图集资源。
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

/// 按相对路径持有图片和图集布局，供场景和素材预览共用。
#[derive(Resource, Default)]
pub struct LoadedImages(HashMap<&'static str, LoadedImage>);

struct LoadedImage {
    image: Handle<Image>,
    atlas: Option<(AtlasLayout, Handle<TextureAtlasLayout>)>,
}

impl LoadedImages {
    /// 传入静态图片或图集定义，获取完整原图的句柄。图片未加载时返回 `None`。
    ///
    /// # 示例
    ///
    /// 用 `preview_item(&images, YELLOW_KEY)` 预览黄钥匙。
    ///
    /// ```rust
    /// use bevy::prelude::*;
    /// use mota_image::{ImageInfo, LoadedImages};
    ///
    /// fn preview_item(images: &LoadedImages, item: ImageInfo) -> Option<Sprite> {
    ///     let image = images.image(item)?;
    ///     Some(Sprite::from_image(image.clone()))
    /// }
    /// ```
    pub fn image(&self, info: impl AsRef<EmbeddedImage>) -> Option<&Handle<Image>> {
        Some(&self.0.get(info.as_ref().path)?.image)
    }

    /// 获取图集布局的句柄。图集未加载或切分规则与注册时不一致时返回 `None`。
    ///
    /// # 示例
    ///
    /// 用 `preview_third_frame(&images, GREEN_SLIME)` 预览绿头怪的第三帧。
    /// 用同一份图集定义获取[原图](Self::image)和布局，帧索引从 0 开始。
    ///
    /// ```rust
    /// use bevy::prelude::*;
    /// use mota_image::{AtlasInfo, LoadedImages};
    ///
    /// fn preview_third_frame(images: &LoadedImages, info: AtlasInfo) -> Option<Sprite> {
    ///     let image = images.image(info)?;
    ///     let layout = images.layout(info)?;
    ///     let atlas = TextureAtlas {
    ///         layout: layout.clone(),
    ///         index: 2,
    ///     };
    ///     Some(Sprite::from_atlas_image(image.clone(), atlas))
    /// }
    /// ```
    pub fn layout(&self, info: AtlasInfo) -> Option<&Handle<TextureAtlasLayout>> {
        let (grid, handle) = self.0.get(info.image.path)?.atlas.as_ref()?;
        (*grid == info.layout).then_some(handle)
    }

    pub(crate) fn sprite(&self, path: &str, frame: Option<(AtlasLayout, usize)>) -> Result<Sprite> {
        let loaded = self
            .0
            .get(path)
            .ok_or_else(|| format!("图片未加载：{path}"))?;
        match (&loaded.atlas, frame) {
            (None, None) => Ok(Sprite::from_image(loaded.image.clone())),
            (Some((grid, layout)), Some((expected, index))) if *grid == expected => {
                let count = grid.columns as usize * grid.rows as usize;
                if index >= count {
                    return Err(format!("图集 {path} 只有 {count} 帧，无法显示索引 {index}").into());
                }
                Ok(Sprite::from_atlas_image(
                    loaded.image.clone(),
                    TextureAtlas {
                        layout: layout.clone(),
                        index,
                    },
                ))
            }
            _ => Err(format!("图片引用与注册的图集布局不一致：{path}").into()),
        }
    }
}

fn load_images(
    root: Res<ImageGroup>,
    mut loaded: ResMut<LoadedImages>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    load_group(&root, &mut loaded, &mut images, &mut layouts);
}

fn load_group(
    group: &ImageGroup,
    loaded: &mut LoadedImages,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) {
    for entry in &group.entries {
        let (source, layout) = match entry {
            ImageEntry::Group(child) => {
                load_group(child, loaded, images, layouts);
                continue;
            }
            ImageEntry::Image(info) => (info.image, None),
            ImageEntry::Atlas(info) => (info.image, Some(info.layout)),
        };
        let path = source.path;
        if let Some(existing) = loaded.0.get(path) {
            if existing.atlas.as_ref().map(|(grid, _)| *grid) != layout {
                tracing::error!(asset_id = path, "图片定义冲突，保留首次加载的定义");
            }
            continue;
        }
        match decode(source, layout, images, layouts) {
            Ok(image) => {
                loaded.0.insert(path, image);
            }
            Err(error) => tracing::error!(asset_id = path, %error, "无法加载图片"),
        }
    }
}

fn decode(
    source: EmbeddedImage,
    layout: Option<AtlasLayout>,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
) -> Result<LoadedImage> {
    let extension = Path::new(source.path)
        .extension()
        .and_then(|ext| ext.to_str())
        .ok_or("缺少图片扩展名")?;
    let image = Image::from_buffer(
        source.bytes,
        ImageType::Extension(extension),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::nearest(),
        default(),
    )?;
    let atlas = if let Some(grid) = layout {
        // 先校验整张图的尺寸，避免无效行列数进入 Bevy 的布局生成循环。
        if grid.frame_width.checked_mul(grid.columns) != Some(image.width())
            || grid.frame_height.checked_mul(grid.rows) != Some(image.height())
        {
            return Err(format!("图集布局 {grid:?} 与图片尺寸 {} 不符", image.size()).into());
        }
        let layout = TextureAtlasLayout::from_grid(
            UVec2::new(grid.frame_width, grid.frame_height),
            grid.columns,
            grid.rows,
            None,
            None,
        );
        Some((grid, layouts.add(layout)))
    } else {
        None
    };
    Ok(LoadedImage {
        image: images.add(image),
        atlas,
    })
}
