# mota_game_flows · 游戏流程

```text
src/
├── lib.rs         # 导出剧情消息、事件目录与流程安装入口
├── catalog.rs     # 编排接触交互、战斗胜利、机关联动与剧情分支
├── music.rs       # 进入地图时按区域和红龙状态选曲
├── messages.rs    # 声明祭坛、守卫、封印和宝库等剧情消息
├── conditions.rs  # 检查勇士的操作权和当前状态，判断能否发起交互
└── actions.rs     # 接管与归还勇士操作权，发出后续剧情消息
```
