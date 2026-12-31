//! Player 的音乐、音效和语音控制。

mod playback;
mod volume;

pub use playback::{PlaybackPlugin, PlayingVoice, VoicePlayback};
pub use volume::AudioChannel;
