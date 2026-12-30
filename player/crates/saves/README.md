# player_saves · 存档、读档与撤回

```text
src/
├── lib.rs     # 导出安装入口
├── plugin.rs  # 装配共用的按键处理和正常模式的画面
├── input.rs   # 定位档位，处理保存、读取与返回
├── undo.rs    # 处理退格键和战败自动撤回，恢复游玩画面
├── preview.rs # 从独立世界绘制静态地图和状态栏
└── view.rs    # 档位编号、保存时间和游戏内提示框
```
