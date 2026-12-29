# mota_player · Player 程序入口

```text
player/
├── src/                   # 程序入口
│   └── main.rs            # 装配窗口或无窗口模式，启动游戏并处理运行错误
└── crates/                # Player 专用功能
    ├── config/            # Player 本机配置
    ├── window/            # 游戏窗口与画布
    ├── lifecycle/         # 界面状态与退出
    ├── keyboard/          # 键盘输入
    ├── brp/               # 开发调试
    ├── title_screen/      # 标题界面
    ├── map_scene/         # 地图画面与相机
    ├── movement/          # 移动输入与画面
    ├── map_overlay/       # 地图伤害与攻击临界
    ├── status_bar/        # 状态栏
    ├── dialogue/          # 剧情对话界面
    ├── shop/              # 金币商店界面
    ├── game_menu/         # 游戏内菜单
    ├── monster_handbook/  # 怪物手册
    ├── floor_travel/      # 楼层传送界面
    └── game_over/         # 游戏结束界面
```

在工作区根目录运行 `cargo run --bin Player`。开发构建启用 BRP 后，可用 `cargo run --bin Player -- --headless` 启动无窗口模式。更多操作见[常用命令](../rules/common-commands.md)。
