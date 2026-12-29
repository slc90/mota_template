# Player

`src/main.rs` 装配正常模式或无图形界面模式。运行方式见[常用命令](../rules/common-commands.md)。

每次按键开始时，`keyboard` 记录当前界面和勇士的操作状态。各功能向 `HandleInput` 注册自己的按键处理系统。全部处理完毕后，`AfterInput` 同步楼层预览，下次按键读取新的状态。

| crate | 职责 |
| --- | --- |
| config、window、lifecycle | 本机设置、窗口画布、界面状态及退出 |
| brp、keyboard | 远程查询、按键输入和调度 |
| map_scene、map_overlay | 地图画面和相机、伤害与攻击临界 |
| movement | 方向键、转向和行走表现 |
| status_bar、dialogue、shop | 状态栏、对话与金币商店 |
| title_screen、game_over | 标题菜单与游戏结束 |
| game_menu、monster_handbook、floor_travel | 游戏内菜单与物品栏、怪物手册、楼层选择与预览 |
