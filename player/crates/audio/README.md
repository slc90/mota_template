# player_audio · 音乐、音效和语音播放

```text
src/
├── lib.rs       # 导出播放插件 PlaybackPlugin 和音频分类 AudioChannel
├── playback.rs  # 循环播放背景音乐，响应换曲、停播和音效请求，跳过过场时略过动作音效，单独播放一句语音
└── volume.rs    # 为新建的播放实体设置音量，调节音量时同步更新正在播放的音乐、音效和语音
```

换层后若[本局曲目](../../../crates/gameplay/audio/README.md)不变，音乐会接着播放。音效每次从头播放，可以重叠。调节音量时保留播放进度。
