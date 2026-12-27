use crate::loader::Layouts;
use bevy::{ecs::template::template, prelude::*};
use mota_image::{ImageInfo, LoadedImages};

/// 一张原图上的规则网格，帧从左到右、从上到下排列。
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct AtlasLayout {
    /// 单帧像素宽度。
    pub frame_width: u32,
    /// 单帧像素高度。
    pub frame_height: u32,
    /// 每行的帧数。
    pub columns: u32,
    /// 帧的行数。
    pub rows: u32,
}

/// 数据库中的一份切分定义。多个定义可以引用同一张原图。
#[derive(Clone, Copy)]
pub struct AtlasInfo {
    /// 已登记的原图。
    pub image: ImageInfo,
    /// 切分参数。
    pub layout: AtlasLayout,
}

impl AtlasInfo {
    /// 指定从零开始的帧，例如 `@{GREEN_SLIME_ATLAS.frame(0)}`。
    pub fn frame(self, index: usize) -> impl Scene {
        let sprite = template(move |context| {
            let world = context.entity.world();
            let path = self.image.image.path;
            let image = world
                .resource::<LoadedImages>()
                .image(self.image)
                .ok_or_else(|| format!("图集原图未加载：{path}，帧索引 {index}"))?;
            let layout = world.resource::<Layouts>().get(self).ok_or_else(|| {
                format!("图集 {path} 缺少有效布局 {:?}，帧索引 {index}", self.layout)
            })?;
            let count = self.layout.columns as usize * self.layout.rows as usize;
            if index >= count {
                return Err(format!("图集 {path} 只有 {count} 帧，无法显示索引 {index}").into());
            }
            Ok(Sprite::from_atlas_image(
                image.clone(),
                TextureAtlas {
                    layout: layout.clone(),
                    index,
                },
            ))
        });
        bsn! { ~{sprite} }
    }
}
