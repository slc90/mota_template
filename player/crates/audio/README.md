# player_audio · 播放音量

播放实体通过 `AudioChannel::Music` 或 `AudioChannel::Sound` 选择对应的音量。开始播放时使用当前设置，调整音量时保留播放进度。

```text
src/
├── lib.rs     # 导出音频分类与音量插件
└── volume.rs  # 同步待播放和正在播放的音量
```
