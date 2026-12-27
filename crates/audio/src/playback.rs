use crate::{EmbeddedAudio, MusicInfo, SoundInfo};
use bevy_ecs::prelude::Resource;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use std::{io::Cursor, time::Duration};

type AudioResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;

impl EmbeddedAudio {
    fn decode(self) -> AudioResult<Decoder<Cursor<&'static [u8]>>> {
        Ok(Decoder::builder()
            .with_data(Cursor::new(self.bytes))
            .with_byte_len(self.bytes.len() as u64)
            .with_seekable(true)
            .build()?)
    }

    /// 读取文件时长。无法确定时长时返回 `None`。
    pub fn duration(self) -> AudioResult<Option<Duration>> {
        Ok(self.decode()?.total_duration())
    }
}

/// 共享设备输出，首次播放时打开。
#[derive(Resource, Default)]
pub struct AudioOutput(Option<MixerDeviceSink>);

impl AudioOutput {
    /// 从指定位置试听音乐，音量为线性倍数。
    pub fn music(
        &mut self,
        music: MusicInfo,
        start: Duration,
        volume: f32,
    ) -> AudioResult<Playback> {
        self.play(music.audio, start, volume)
    }

    /// 从头播放一次音效。
    pub fn sound(&mut self, sound: SoundInfo) -> AudioResult<Playback> {
        self.play(sound.audio, Duration::ZERO, 1.)
    }

    fn play(&mut self, file: EmbeddedAudio, start: Duration, volume: f32) -> AudioResult<Playback> {
        let mut decoder = file.decode()?;
        let duration = decoder.total_duration();
        let start = start.min(duration.unwrap_or(Duration::MAX));
        if !start.is_zero() {
            decoder.try_seek(start)?;
        }
        let output = match &mut self.0 {
            Some(output) => output,
            slot @ None => {
                let mut sink = DeviceSinkBuilder::open_default_sink()?;
                sink.log_on_drop(false);
                slot.insert(sink)
            }
        };
        let player = Player::connect_new(output.mixer());
        player.set_volume(volume);
        player.append(decoder);
        Ok(Playback {
            player,
            offset: start,
            duration,
        })
    }
}

/// 持有一次播放，释放句柄即停止。
pub struct Playback {
    player: Player,
    // 解码流在加入播放器之前可能已定位，播放器从接入点开始计时。
    offset: Duration,
    duration: Option<Duration>,
}

impl Playback {
    /// 是否自然播放完毕。
    pub fn finished(&self) -> bool {
        self.player.empty()
    }
    /// 是否暂停。
    pub fn paused(&self) -> bool {
        self.player.is_paused()
    }
    /// 保留当前位置。
    pub fn pause(&self) {
        self.player.pause();
    }
    /// 从暂停位置继续。
    pub fn resume(&self) {
        self.player.play();
    }
    /// 设置当前播放的线性音量。
    pub fn set_volume(&self, value: f32) {
        self.player.set_volume(value);
    }
    /// 相对于文件开头的播放位置。
    pub fn position(&self) -> Duration {
        (self.offset + self.player.get_pos()).min(self.duration.unwrap_or(Duration::MAX))
    }
    /// 定位到文件中的绝对时间，保留暂停状态。
    pub fn seek(&mut self, target: Duration) -> AudioResult<()> {
        self.player
            .try_seek(target.min(self.duration.unwrap_or(Duration::MAX)))?;
        self.offset = Duration::ZERO;
        Ok(())
    }
}
