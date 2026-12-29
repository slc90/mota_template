# player_floor_travel · 楼层传送界面

```text
src/
├── lib.rs         # 导出楼传操作、预览同步、界面插件和按键注册入口
├── input.rs       # 处理楼传快捷键、方向选择、确认和返回
├── navigation.rs  # 供物品菜单与 G 键共用，管理分区和楼层选择
├── preview.rs     # 切换预览地图，取消时恢复原层画面与动画帧
└── view.rs        # 在状态栏区域绘制分区名和楼层列表
```
