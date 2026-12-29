# player_movement · 移动输入与画面

```text
src/
├── lib.rs       # 导出移动插件和移动结束调度标记
├── movement.rs  # 转交方向键与 Z 键输入，处理失焦和移动结束
└── display.rs   # 根据朝向与行走进度同步勇士画面
```
