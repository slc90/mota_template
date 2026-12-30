# player_replay · 录像回放

```text
src/
├── lib.rs       # 导出回放插件
├── plugin.rs    # 从标题打开录像，装配回放和返回标题的流程
├── playback.rs  # 回放移动、传送、购买、用药、装备穿脱和主动技能切换，控制播放速度、等待和跳转
└── view.rs      # 进度条、鼠标操作和当前步数
```

[录制操作](../brp/README.md#录制一段路线) · [文件和播放流程](../../../docs/design/录像与回放.md)
