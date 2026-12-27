use crate::EmbeddedAudio;
use bevy::{audio::Source, prelude::*};
use std::{io::Cursor, time::Duration};

/// 同一音频文件在目录和播放实体中共用的资源。
#[derive(Clone)]
pub struct LoadedAudio {
    /// 交给 Bevy 音频播放器的资源句柄。
    pub source: Handle<AudioSource>,
    /// 解码器报告的总时长。部分格式可能无法确定时长。
    pub duration: Option<Duration>,
}

impl EmbeddedAudio {
    /// 先检查嵌入的音频，再将可解码的文件注册为 Bevy 资源。
    pub fn load(self, assets: &mut Assets<AudioSource>) -> Result<LoadedAudio> {
        let source = AudioSource {
            bytes: self.bytes.into(),
        };
        // AudioSource::decoder 遇到无效文件会 panic。用同一解码器的可失败入口探测时长。
        let decoder = <AudioSource as Decodable>::Decoder::builder()
            .with_byte_len(self.bytes.len() as u64)
            .with_data(Cursor::new(source.clone()))
            .build()?;
        Ok(LoadedAudio {
            source: assets.add(source),
            duration: decoder.total_duration(),
        })
    }
}
