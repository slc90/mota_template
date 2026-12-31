use bevy::math::{IVec2, UVec2};
use mota_atlas::{AtlasFrame, AtlasInfo};
use mota_image::ImageInfo;
use std::time::Duration;

/// 一段可被多个对象引用的动画。
#[derive(Clone, Copy)]
pub struct Animation {
    /// 动画名称。
    pub name: &'static str,
    /// 播放完一轮后的处理方式。
    pub repeat: Repeat,
    /// 依播放顺序排列的画面。
    pub frames: Frames,
}

/// 动画的循环规则。
#[derive(Clone, Copy)]
pub enum Repeat {
    /// 播放一遍。
    Once,
    /// 播放完最后一帧后回到第一帧。
    Loop,
}

/// 同一动画的所有帧采用同一种画面定义。
#[derive(Clone, Copy)]
pub enum Frames {
    /// 按索引从同一图集依次取帧。
    Atlas {
        /// 共用的切分规则。
        atlas: AtlasInfo,
        /// 每次取帧都有独立的停留时间。
        sequence: &'static [Frame<usize>],
    },
    /// 每帧的图层从底向上排列。
    Composite(&'static [Frame<&'static [Layer]>]),
}

/// 时间轴上的一次画面停留。
#[derive(Clone, Copy)]
pub struct Frame<T> {
    /// 画面内容。
    pub content: T,
    /// 停留时间。
    pub duration: Duration,
}

impl<T> Frame<T> {
    /// 按毫秒指定停留时间。
    pub const fn new(content: T, millis: u64) -> Self {
        Self {
            content,
            duration: Duration::from_millis(millis),
        }
    }
}

/// 组合动画中的一层。
#[derive(Clone, Copy)]
pub struct Layer {
    /// 此层使用的画面。
    pub source: Source,
    /// 相对动画基准点的像素偏移，向右、向上为正。
    pub offset: IVec2,
    /// 指定图层显示的宽高，未指定时沿用原图或图集帧尺寸。
    pub size: Option<UVec2>,
    /// 不透明度，255 为完全不透明。
    pub opacity: u8,
}

impl Layer {
    /// 按素材原始尺寸和透明度显示。
    pub const fn new(source: Source, offset: IVec2) -> Self {
        Self {
            source,
            offset,
            size: None,
            opacity: 255,
        }
    }
}

/// 一个图层使用的素材或图集帧。
#[derive(Clone, Copy)]
pub enum Source {
    /// 使用完整原图。
    Image(ImageInfo),
    /// 使用图集中从零开始的指定帧。
    Atlas(AtlasFrame),
}
