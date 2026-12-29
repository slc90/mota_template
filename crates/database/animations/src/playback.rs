use crate::{Animation, Frame, Frames, Layer, Repeat, Source};
use bevy::math::IVec2;
use std::{borrow::Cow, time::Duration};

/// 一次独立的动画播放。调用方提供时间增量，按当前帧的图层顺序绘制。
pub struct Playback {
    frames: Vec<Frame<Cow<'static, [Layer]>>>,
    repeat: Repeat,
    cycle: u128,
    index: usize,
    elapsed: u128,
    playing: bool,
}

impl Playback {
    /// 从第一帧开始播放。空序列和停留时间为零的帧无法播放。
    pub fn new(clip: Animation) -> Option<Self> {
        let frames: Vec<_> = match clip.frames {
            Frames::Atlas { atlas, sequence } => sequence
                .iter()
                .map(|frame| Frame {
                    content: Cow::Owned(vec![Layer {
                        source: Source::Atlas(atlas.frame(frame.content)),
                        offset: IVec2::ZERO,
                    }]),
                    duration: frame.duration,
                })
                .collect(),
            Frames::Composite(sequence) => sequence
                .iter()
                .map(|frame| Frame {
                    content: Cow::Borrowed(frame.content),
                    duration: frame.duration,
                })
                .collect(),
        };
        if frames.is_empty() || frames.iter().any(|frame| frame.duration.is_zero()) {
            return None;
        }
        let cycle = frames.iter().map(|frame| frame.duration.as_nanos()).sum();
        Some(Self {
            frames,
            repeat: clip.repeat,
            cycle,
            index: 0,
            elapsed: 0,
            playing: true,
        })
    }

    /// 依播放顺序列出各帧的停留时间和图层，重复取帧仍占据独立位置。
    pub fn frames(&self) -> impl ExactSizeIterator<Item = (Duration, &[Layer])> {
        self.frames
            .iter()
            .map(|frame| (frame.duration, frame.content.as_ref()))
    }

    /// 当前播放位置，从零开始。
    pub fn index(&self) -> usize {
        self.index
    }

    /// 当前帧的图层，从底到顶排列。
    pub fn layers(&self) -> &[Layer] {
        &self.frames[self.index].content
    }

    /// 是否正在随时间推进。
    pub fn is_playing(&self) -> bool {
        self.playing
    }

    /// 保留当前帧内的播放进度。
    pub fn pause(&mut self) {
        self.playing = false;
    }

    /// 从暂停处继续，单次播放结束后再次播放会从头开始。
    pub fn play(&mut self) {
        if self.elapsed == self.frames[self.index].duration.as_nanos() {
            self.restart();
        } else {
            self.playing = true;
        }
    }

    /// 回到第一帧并开始播放。
    pub fn restart(&mut self) {
        self.index = 0;
        self.elapsed = 0;
        self.playing = true;
    }

    /// 停在指定帧的开头，越界时取最后一帧。
    pub fn seek(&mut self, index: usize) {
        self.index = index.min(self.frames.len() - 1);
        self.elapsed = 0;
        self.playing = false;
    }

    /// 跨帧保留剩余时间，循环动画跳过完整周期，单次动画停在末帧。
    pub fn advance(&mut self, delta: Duration) {
        if !self.playing {
            return;
        }
        self.elapsed += match self.repeat {
            Repeat::Once => delta.as_nanos(),
            Repeat::Loop => delta.as_nanos() % self.cycle,
        };
        loop {
            let duration = self.frames[self.index].duration.as_nanos();
            if self.elapsed < duration {
                break;
            }
            self.elapsed -= duration;
            if self.index + 1 < self.frames.len() {
                self.index += 1;
            } else if matches!(self.repeat, Repeat::Loop) {
                self.index = 0;
            } else {
                self.elapsed = duration;
                self.playing = false;
                break;
            }
        }
    }
}
