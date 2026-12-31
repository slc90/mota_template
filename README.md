# 魔塔工程

[Codex 制塔手册](guide/README.md)按任务提供源码入口、修改示例与验证方法。

## 生成一座新塔

准备 Git、PowerShell 7 和 cargo-generate（已用 0.26.0 验证）。从存放新工程的父目录运行下列命令。

```powershell
cargo generate --git https://github.com/slc90/mota_template
```

输入工程名和游戏窗口标题，允许执行本模板的 PowerShell 初始化脚本。工程名用于目录和录像标识，标题可以用中文。保留下划线等原始拼写时加 `--force`。也可以从本地已提交的版本生成。

```powershell
cargo generate --git .\mota_template --name eternal_tower --force --define "game_title=永恒之塔"
```

新塔保留完整的示例内容、Player、Viewer、发布工具、制塔手册、开发规则和 BRP 配置。默认在新目录初始化独立 Git 仓库，启用 `.githooks`。`--init` 沿用已有目录的 Git 设置。样板维护资料 `docs/`、生成脚本和本机文件不进入新塔。

素材单独准备。若本机已有样板素材，将根目录的 `assets/` 复制到新塔根目录，构建 Player 前确认 `player/build.rs` 引用的图标存在。下文的素材检查命令可列出登记的缺失项。

## 维护样板

```text
mota_template/
├── Cargo.toml      # Rust 工作区成员、依赖和构建配置
├── cargo-generate.toml # 项目生成选项与替换范围
├── .template-hooks/    # 新塔首页和仓库初始化
├── Cargo.lock      # 工作区依赖版本
├── assets/         # Player 与 Viewer 共用的外部素材
│   ├── images/     # 图片
│   ├── music/      # 音乐
│   ├── sounds/     # 音效
│   └── voices/     # 对话语音
├── crates/         # game/ 下的制塔内容、游戏规则和共用库
├── player/         # 用键盘游玩、买卖和使用物品，按 U 切换勇士，用鼠标控制录像回放
├── viewer/         # 只读查看地图、事件、数据库和素材
├── tools/          # 游戏发布工具
├── guide/          # 随工程提供的 Codex 制塔手册
├── docs/           # 工程文档
│   ├── features/   # 功能需求
│   └── design/     # 架构和功能设计
├── AGENTS.md       # 工程导航与开发约定
├── rules/          # 常用命令、crate 划分、日志和提交规则
├── .cargo/         # 发布命令和 Windows 链接器配置
├── .githooks/      # 提交前检查
├── .gitattributes  # Git 文件属性
├── .gitignore      # 本地素材与构建产物等忽略项
└── rustfmt.toml    # Rust 格式化配置
```

[Player](player/README.md) · [Viewer](viewer/README.md) · [游戏定义与规则](crates/README.md)

## 自定义游戏窗口

在[本塔设定](crates/game/settings/README.md)修改窗口名称、录像标识与撤回规则。在 [Player 标题栏](player/crates/window/src/title_bar.rs)中编排左侧内容。在 [Player 构建脚本](player/build.rs)中选择一张 PNG，供 Player.exe 和 Windows 任务栏共用。样板三处都使用黄钥匙。

## 一楼剧情

选择「开始游戏」后自动播放「沉默的晨钟」。演出期间可按 Esc 跳过。读档直接回到保存的位置。

在一楼 (9, 2) 找守卫，选择是否接下寻剑委托。在西侧踏板东边一格 (3, 5) 观看宝剑升起的演出，取得宝剑后再找守卫，选择继续探索或离开魔塔。离塔时，最初的回答决定宝剑的归属和结局。还剑后观看「守诺之人」的钟楼与飞鸟，带剑离开则观看「远行之剑」的晨雾小路。

携带宝剑击败一楼红龙时，镜头切到二楼展示封印门打开的过程。勇士留在一楼。

## 运行

本地素材不随 Git 提交。构建 Player 前需准备窗口图标。运行前按[图片](crates/game/assets/image/src)、[音乐](crates/game/assets/music/src/catalog.rs)、[音效](crates/game/assets/sounds/src/catalog.rs)和[语音](crates/game/assets/voices/src/catalog.rs)中声明的相对路径准备文件。Windows MSVC 构建还需将 mold 3.1 或更高版本的 `mold-link.exe` 加入 PATH。

开发构建直接读取工作区的 `assets/`，发布构建读取可执行文件旁的同名目录。替换已有文件后重启程序即可，修改 Rust 中的登记路径或更换 Windows 程序图标需要重新构建。

在工作区运行 `cargo run --bin Viewer -- --check-assets` 可检查图片、音乐、音效和语音目录，列出缺失或无法识别的文件。该命令只检查文件头和音频格式，不打开窗口。

开发和验证 Player 时，使用 BRP 的 [`brp_launch`](rules/common-commands.md#通过-brp-启动-player) 启动游戏。

日常游玩或查看工程时，在工作区根目录用 PowerShell 运行以下命令。

```powershell
# 游玩
cargo run --bin Player

# 查看工程
cargo run --bin Viewer
```

## 发布游戏

在工作区根目录执行以下任一命令。

```powershell
# 默认发布到 target/release/
cargo dist

# 发布到指定目录
cargo dist "D:\游戏\我的魔塔"
```

命令先检查素材，再单独构建 Release 版 Player，将 `Player.exe` 和登记的外部文件放到输出目录。图片、音乐、音效和语音保留在 `assets/` 下的相对路径。合成音效随程序提供。

再次发布时，只覆盖内容有变化的同名文件。已有存档、配置、录像及其他文件都会保留，取消登记的旧素材也不会自动删除。需要一份干净的游戏目录时，请指定一个空目录。普通的 `cargo build --release` 只负责编译。

[功能需求](docs/features/README.md) · [项目架构](docs/design/项目架构.md) · [常用命令](rules/common-commands.md)
