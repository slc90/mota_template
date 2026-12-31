use bevy::prelude::*;
use mota_audio::SoundInfo;
use mota_image::ImageInfo;

/// 在游戏画布上按先后顺序叠放的内容。
pub enum Content {
    /// 带字号的文字。
    Caption(&'static str, f32),
    /// 使用素材目录的原图。
    Picture(ImageInfo),
}

/// 画布中的一个图层。坐标以游戏画布左上角为原点，时间以秒为单位。
pub struct Layer {
    /// 图层内容。
    pub content: Content,
    /// 左上角的起点。
    pub from: Vec2,
    /// 左上角的终点。
    pub to: Vec2,
    /// 图片尺寸或文字居中显示的区域。
    pub size: Vec2,
    /// 开始出现的时间。
    pub start: f32,
    /// 包含淡入淡出的总时长。
    pub duration: f32,
    /// 淡入和淡出各自的时长。
    pub fade: Vec2,
}

/// 取指定时间段的平滑进度。零时长表示直接切换。
pub fn progress(t: f32, start: f32, duration: f32) -> f32 {
    if t < start {
        return 0.;
    }
    if duration == 0. {
        return 1.;
    }
    let x = ((t - start) / duration).min(1.);
    x * x * (3. - 2. * x)
}

/// 画面底层的动态场景。
#[derive(Clone, Copy)]
pub enum Scenery {
    /// 直接在地图上叠放图层。
    Map,
    /// 铺满窗口的纯色。
    Solid(Color),
    /// 变暗、停留，再淡入原画面。
    Black(Transition),
    /// 月夜中的魔塔。
    Night,
    /// 塔门晨雾散去后，沿塔身升至钟楼。
    Belfry,
    /// 从塔门沿小路跟随持剑远行的勇士。
    Road,
    /// 地图上显现宝剑，随后播放升起和归入勇士的动作。
    Altar {
        /// 是否已读完祭坛旁白。
        rising: bool,
    },
}

/// 多个镜头之间的黑场，可分别指定三个阶段时长。
#[derive(Clone, Copy)]
pub struct Transition {
    /// 上一幕变暗。
    pub out: f32,
    /// 黑场停留。
    pub hold: f32,
    /// 下一幕显现。
    pub reveal: f32,
}

/// 同一镜头内的各层和音效共用播放时间。
pub struct Clip {
    /// 在事件流程图中的说明。
    pub name: &'static str,
    /// 结束后保留末帧，直到切换镜头或结束演出。
    pub duration: f32,
    /// 背景。
    pub scenery: Scenery,
    /// 同时编排的图文。
    pub layers: &'static [Layer],
    /// 每声的起始时间和素材。
    pub sounds: &'static [(f32, SoundInfo)],
}
