# player_map_overlay · 地图伤害与攻击临界

```text
src/
├── lib.rs       # 导出地图标注插件
├── plugin.rs    # 注册标注创建与更新系统
├── overlay.rs   # 在怪物战斗格定位标注，按战斗预估刷新文字
├── damage.rs    # 根据预计生命损失选择文字、字号和颜色
└── critical.rs  # 生成下一次攻击临界的提示文字
```
