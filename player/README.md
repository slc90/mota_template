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
    ├── game_menu/     # 游戏内菜单的分栏画面、物品列表与键盘导航
    ├── floor_travel/  # 浏览已访问楼层，预览地图并发起传送
    ├── map_damage/    # 在游玩和楼层预览时显示伤害与攻击临界
    ├── movement/      # 控制勇士的朝向、行走和地图接触
    ├── new_game/      # 创建全塔实体并建立索引，初始化本局状态
    ├── map_scene/     # 在常驻地图之间移动勇士并切换渲染子树
    └── play_view/     # 定位地图相机，显示状态栏、对话和金币商店
```
