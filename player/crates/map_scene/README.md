# player_map_scene · 地图画面与相机

```text
src/
├── lib.rs     # 导出地图场景插件和存档预览定位数据 PreviewFocus
├── plugin.rs  # 换层时切换地图画面，显示新掉落的道具，装配相机系统
└── camera.rs  # 创建地图相机，按当前游戏或存档预览中的楼层尺寸和勇士位置确定视野
```
