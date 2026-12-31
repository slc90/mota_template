# mota_game_audio · 背景音乐与音效

```text
src/
├── lib.rs    # 导出 Track、BackgroundMusic 和 PlaySound
├── music.rs  # 记录本局曲目或停播状态，供事件切换音乐
└── sound.rs  # 每次执行 PlaySound 时发出一次音效播放请求
```

[游戏流程](../../game/events/README.md)决定何时切换音乐或触发音效。[Player](../../../player/crates/audio/README.md) 负责播放和音量控制。读档或撤回时恢复本局的背景音乐状态，已触发的音效不会重播。
