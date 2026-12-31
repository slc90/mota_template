# player_movement · 移动输入与画面

```text
src/
├── lib.rs       # 导出移动插件、apply_movement 和移动结束调度标记
├── movement.rs  # 处理方向键与 Z 键输入、窗口失焦和移动结束
└── display.rs   # 根据朝向与行走进度同步勇士画面，按行动方式显示同层伙伴，按剧情路线更新角色位置
```

键盘操作和录像回放都通过 `apply_movement` 将输入交给[移动规则](../../../crates/gameplay/movement/README.md)。
