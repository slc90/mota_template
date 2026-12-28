```text
player/
├── src/
│   └── main.rs    # 装配启动流程，处理启动和开局失败
└── crates/
    ├── brp/           # 注册开发构建的远程方法和代理工具
    ├── config/        # 加载并校验 Player 本机配置
    ├── window/        # 创建固定尺寸的 Widgetry 窗口和游戏画布
    ├── keyboard/      # 将按键和快捷键转换为操作消息
    ├── action_router/ # 按当前界面分派键盘操作
    ├── lifecycle/     # 管理界面状态、地图暂停与恢复、开局和退出请求
    ├── title_screen/  # 绘制启动页面，响应菜单选择和确认
    ├── game_menu/     # 游戏内菜单的分栏画面与键盘导航
    ├── new_game/      # 建立地图索引并从指定的起始地图创建本局状态
    ├── map_scene/     # 打开楼层，换层时保留勇士并设置落点
    └── play_view/     # 定位地图相机，显示楼层名、勇士行走图、属性和异常状态
```
