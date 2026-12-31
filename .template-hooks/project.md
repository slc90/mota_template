# {{game_title}}

从 [Codex 制塔手册](guide/README.md) 按任务查找源码入口。游戏设定、素材登记、数据库、地图和剧情放在 [crates/game](crates/game/README.md)。玩法规则与游戏进度在 [crates](crates/README.md) 的相邻模块中。

## 准备工程

- 工程标识保存在 `crates/game/settings/project.txt`。改标题时只需编辑 `crates/game/settings/title.txt`。
- 在根目录准备 `assets/`，包括 `images/`、`music/`、`sounds/`、`voices/`。本地素材不随 Git 提交。构建 Player 前先准备 `player/build.rs` 里使用的 PNG 图标。
- Windows MSVC 使用 `mold-link.exe` 3.1 或更高版本。开发命令使用 PowerShell 7。首次克隆已有仓库后用 `git config --local core.hooksPath .githooks` 启用提交检查。

## 开发与发布

```powershell
cargo run --bin Viewer -- --check-assets
cargo run --bin Viewer
cargo dist
```

[启动和调试 Player](guide/调试.md) · [工程命令](rules/common-commands.md) · [发布工具](tools/dist/README.md)
