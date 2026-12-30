# player_lifecycle · 界面状态与退出

```text
src/
├── records.rs    # 存读档入口、档位和提示框状态
├── lib.rs     # 导出界面状态、地图活动调度和生命周期插件
├── screen.rs  # 定义各界面、菜单选择、物品焦点与装备选择、开局请求与无窗口模式标记
└── plugin.rs  # 管理地图活动的执行条件和程序退出
```
