# mota_player · Player 程序入口

在 [title.txt](../crates/game/settings/title.txt) 修改窗口名称。在 [title_bar.rs](crates/window/src/title_bar.rs) 中调整标题栏。要更换 Player.exe 和任务栏图标，修改 [build.rs](build.rs) 中的 `ICON`，指向相对 `player/` 的透明方形 PNG，再重新构建。构建时自动生成多尺寸 ICO，窗口图标随程序发布。游戏素材在运行时读取，开发构建使用工作区的 `assets/`，发布构建使用 Player.exe 旁的 `assets/`。

在工作区根目录用 `cargo dist` 发布到 `target/release/`，或用 `cargo dist "D:\游戏\我的魔塔"` 指定游戏目录。发布命令同时准备 `Player.exe` 和所需的 `assets/`。

在地图上停稳后按 U，使用方向键选择勇士，按 Enter 切换，按 Esc 或 X 取消。

过场中按 Esc 跳过演出，遇到选项时仍需回答。

对话中按 Enter 推进，A 开关自动播放，Ctrl 跳到问题或本段末尾。用 ↑ ↓ 选择回答，按 Enter 确认。

在菜单的「对话手册」里，← → 切换对话和线索，↑ ↓ 选择条目，PageUp / PageDown 翻页。按 Enter 进入正文，选中带喇叭图标的台词后按 Enter 回听。

按 Esc 或 X 打开菜单，选择「物品」并按 Enter 进入列表。左右切换分类，上下选择道具。需要指定方向时，先在地图上按 Z 转向。物品详情用红字提示不可用原因，按 Enter 成功使用主动道具后回到地图，按 Backspace 可以撤回。

```text
player/
├── build.rs               # 将 PNG 制成多尺寸图标并嵌入 Player.exe，内容不变时复用 ICO
├── src/                   # 程序入口
│   └── main.rs            # 装配窗口和任务栏图标或无窗口模式，启动游戏并处理运行错误
└── crates/                # Player 专用功能
    ├── config/            # Player 本机配置
    ├── audio/             # 流式播放背景音乐，预载音效，按句加载语音，分别控制音量
    ├── window/            # 游戏窗口、自定义标题栏与画布
    ├── lifecycle/         # 界面状态与退出
    ├── keyboard/          # 键盘输入
    ├── brp/               # 开发调试、勇士状态查询与定位、路线录制
    ├── title_screen/      # 标题界面
    ├── settings/          # 游戏设置的键盘操作和设置项显示
    ├── map_scene/         # 地图画面、剧情镜头、行走受伤特效、对象外观刷新、掉落物显示与相机
    ├── movement/          # 移动输入、行走画面与剧情动作
    ├── map_overlay/       # 阶段血条、战斗伤害、攻击临界、危险格边界与行走伤害
    ├── status_bar/        # 左侧状态栏、右侧装备和技能栏、技能快捷键与角色选择窗口
    ├── cutscene/         # 开场、过场画面与跳过操作
    ├── dialogue/          # 立绘、配音、选项、自动阅读和跳过
    ├── replay/            # 打开录像、按步回放与鼠标进度控制
    ├── saves/             # 存档位选择、存读档与撤回操作
    ├── shop/              # 金币商店与全窗口物品商店界面
    ├── game_menu/         # 游戏内菜单、对话与线索手册、物品分类、剧情物品详情与道具使用、装备穿脱
    ├── monster_handbook/  # 本层怪物列表与同步更新的详情
    ├── floor_travel/      # 楼层传送界面
    └── game_over/         # 战败和剧情结局界面
```

开发和验证时[通过 BRP 启动 Player](../rules/common-commands.md#通过-brp-启动-player)。
