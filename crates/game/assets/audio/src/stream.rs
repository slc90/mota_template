use crate::MusicInfo;
use bevy::prelude::*;
use rodio::{Decoder, Source};
use std::{fs::File, io::BufReader, time::Duration};

/// 文件流播放。游戏循环读取同一文件，Viewer 试听一次并允许拖动进度。
#[derive(Asset, TypePath)]
pub enum MusicStream {
    /// 背景音乐。
    Background(MusicInfo),
    /// 单曲试听。
    Preview(MusicInfo),
}

impl MusicInfo {
    fn open(self) -> Result<File> {
        Ok(File::open(mota_asset_files::root()?.join(self.path))?)
    }

    /// 返回字节数和解码器提供的时长。
    pub fn metadata(self) -> Result<(u64, Option<Duration>)> {
        let file = self.open()?;
        Ok((
            file.metadata()?.len(),
            Decoder::try_from(file)?.total_duration(),
        ))
    }
}

type Stream = Box<dyn Source + Send>;

impl MusicStream {
    fn open(&self) -> Result<Stream> {
        match self {
            // 直接让文件解码器回到开头，避免 repeat_infinite 缓存整首曲目的采样。
            Self::Background(info) => {
                let file = info.open()?;
                let decoder = Decoder::builder()
                    .with_byte_len(file.metadata()?.len())
                    .with_data(BufReader::new(file))
                    .build_looped()?;
                Ok(Box::new(decoder))
            }
            Self::Preview(info) => Ok(Box::new(Decoder::try_from(info.open()?)?)),
        }
    }
}

impl Decodable for MusicStream {
    type Decoder = Stream;

    fn decoder(&self) -> Self::Decoder {
        self.open().unwrap_or_else(|error| {
            let (Self::Background(info) | Self::Preview(info)) = self;
            tracing::warn!(asset_id = info.path, %error, "无法播放音乐");
            Box::new(rodio::source::Empty::new())
        })
    }
}
