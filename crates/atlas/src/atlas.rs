use bevy::math::{URect, UVec2};
use mota_image::ImageInfo;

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
    /// 取出从零开始的一帧，可直接作为 BSN 外观使用。
    pub const fn frame(self, index: usize) -> AtlasFrame {
        AtlasFrame { atlas: self, index }
    }
}

/// 场景、动画与详情共用的图集帧引用。
#[derive(Clone, Copy)]
pub struct AtlasFrame {
    /// 使用的切分规则。
    pub atlas: AtlasInfo,
    /// 从左到右、从上到下的帧索引。
    pub index: usize,
}

impl AtlasFrame {
    /// 返回从零开始的列和行。
    pub fn cell(self) -> Option<UVec2> {
        let grid = self.atlas.layout;
        let index = u32::try_from(self.index).ok()?;
        let row = index.checked_div(grid.columns)?;
        (row < grid.rows).then(|| UVec2::new(index % grid.columns, row))
    }

    /// 在原图中的像素范围。
    pub fn region(self) -> Option<URect> {
        let cell = self.cell()?;
        let grid = self.atlas.layout;
        let corner = |v: UVec2| {
            Some(UVec2::new(
                v.x.checked_mul(grid.frame_width)?,
                v.y.checked_mul(grid.frame_height)?,
            ))
        };
        Some(URect {
            min: corner(cell)?,
            max: corner(cell + UVec2::ONE)?,
        })
    }
}
