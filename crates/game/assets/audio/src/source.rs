use crate::AudioClip;
use bevy::{audio::Source, prelude::*};
use rodio::Decoder;
use std::{
    fs::{self, File},
    io::Cursor,
    time::Duration,
};

impl AudioClip {
    /// 只探测时长，浏览列表时不保留音源或文件句柄。
    pub fn duration(self) -> Result<Option<Duration>> {
        if let Some(synth) = self.synthesis {
            return Ok(Some(synth.duration));
        }
        let file = File::open(mota_asset_files::root()?.join(self.path))?;
        Ok(Decoder::try_from(file)?.total_duration())
    }

    /// 读取短音频并检查能否解码，生命周期由播放实体或音效缓存决定。
    pub fn load(self, assets: &mut Assets<AudioSource>) -> Result<Handle<AudioSource>> {
        let bytes = match self.synthesis {
            Some(synth) => (synth.generate)(synth.duration),
            None => fs::read(mota_asset_files::root()?.join(self.path))?,
        };
        let source = AudioSource {
            bytes: bytes.into(),
        };
        // Bevy 的 AudioSource::decoder 遇到无效数据会 panic，先使用可失败的入口。
        Decoder::builder()
            .with_byte_len(source.bytes.len() as u64)
            .with_data(Cursor::new(source.clone()))
            .build()?;
        Ok(assets.add(source))
    }
}
