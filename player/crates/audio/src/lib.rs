//! Player 的音乐、音效和语音控制。

mod playback;
mod volume;

pub use playback::{PlaybackPlugin, PlayingVoice, PrepareAudio, VoicePlayback};
pub use volume::AudioChannel;
