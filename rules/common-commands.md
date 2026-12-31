# 常用命令

以下命令在 Workspace 根目录执行，并使用 PowerShell 7。

## 格式与静态检查

**Rust 格式检查**

```powershell
cargo fmt --all -- --check
```

**TOML 格式化与检查**

使用 Taplo CLI。尚未安装时可执行：

```powershell
cargo install taplo-cli --locked
```

只格式化本次修改的 TOML 文件，显式指定路径。例如格式化根目录的 `Cargo.toml`：

```powershell
taplo fmt Cargo.toml
```

只检查格式，不修改文件：

```powershell
taplo fmt --check Cargo.toml
```

为兼容 Taplo，需要跨行配置时使用普通表，例如 `[workspace.dependencies.bevy]`，不要在内联表 `{ ... }` 的键值对之间换行；内联表中仍可包含跨行数组。遇到语法错误先修复，不使用 `--force` 强制格式化。

生成 `Cargo.lock` 后，可用以下命令检查 Workspace 清单能否解析。

```powershell
cargo metadata --locked --offline --no-deps --format-version 1
```

**Workspace 编译检查**

```powershell
cargo check --workspace
```

**Workspace Clippy 检查**

```powershell
cargo clippy --workspace --all-targets --no-deps -- -D warnings -D missing_docs
```

## API 文档

生成整个工作区的文档，跳过外部依赖的文档。

```powershell
cargo doc --workspace --no-deps
```

只查看地图组件时，指定包名并打开浏览器。也可以直接打开 `target/doc/mota_map/index.html`。

```powershell
cargo doc -p mota_map --no-deps --open
```

### 对比文档变化

首次使用 [cargo-doc-diff](https://github.com/slc90/cargo-doc-diff) 时，从 GitHub 安装。

```powershell
cargo install --git https://github.com/slc90/cargo-doc-diff.git --locked
cargo doc-diff --version
```

在工作区根目录运行时，默认对比 Viewer。用 `-p` 指定其他包。按需选择一条命令。

```powershell
# 对比 HEAD 和当前工作区
cargo doc-diff

# 只查看地图组件相对 HEAD 的变化
cargo doc-diff -p mota_map

# 查看最近一次提交对地图组件文档的改动
cargo doc-diff -p mota_map HEAD~1 HEAD
```

打开命令最后打印的 HTML 路径。地图组件的默认入口为 `target/doc-diff/mota_map/index.html`。

两个版本都需要包含同名包，并能独立生成文档。新增包第一次提交前，先用 `cargo doc` 查看，提交后即可用该提交作为对比基准。

## 构建

**Workspace 完整构建**

```powershell
cargo build --workspace
```

## 运行与发布

Viewer 和游戏的日常开发、运行与调试都使用 Dev 构建。运行时用 `--bin` 指定要启动的程序。

**启动 Viewer**

```powershell
cargo run --bin Viewer
```

Viewer 使用动态链接。只有在游戏调试完成、准备发布最终版游戏可执行文件时，才使用 Release 构建。

**发布游戏**

用 `cargo dist` 检查素材、单独构建 Release 版 Player 并复制登记的外部素材。默认使用 Cargo 的 Release 输出目录，可以指定其他目录。相对路径从执行命令的目录算起。

```powershell
cargo dist
cargo dist "D:\游戏\我的魔塔"
```

## Git 提交检查

首次克隆后，在当前仓库启用提交钩子。

```powershell
git config --local core.hooksPath .githooks
```

钩子检查已跟踪文件是否还有未暂存修改，并用 Taplo 检查已跟踪的 TOML 文件。它根据暂存的文件类型运行 Rust 格式检查和 Clippy。Clippy 只检查工作区成员的所有目标，跳过第三方依赖。工作区中的 crate 或公开 API 缺少文档注释时，`missing_docs` 会阻止提交。

可以用 `git hook run pre-commit` 手动验证。

## 使用原则

根据修改范围选择必要的构建和检查命令。提交前遵循 [Git 提交规则](git.md)。

## 通过 BRP 启动 Player

在工作区根目录使用 `bevy_brp_mcp` 的 `brp_launch` 启动 Player。不要直接运行 `Player.exe`。开发构建使用 Player 配置中的端口，默认主世界为 15704，渲染世界为 15705。

使用默认端口时，向 `brp_launch` 传入以下参数。

```json
{
  "target_name": "Player",
  "port": 15704,
  "render_port": 15705,
  "ports_from_config": true
}
```

Windows 下的开发构建使用 Rust 动态库。若启动时报 `0xc0000135`，在启动 `bevy_brp_mcp` 的环境中将 `rustc --print target-libdir` 输出的目录加入 `PATH`。

当前 `brp_launch` 需要两个端口都能响应。使用正常窗口模式，不传 `--headless`。通过主世界端口调用 `player/press_key`、`player/state`、`player/hero` 和 `world.query` 操作游戏和检查状态，用 `brp_extras_screenshot` 核对画面，完成后用 `brp_shutdown` 关闭 Player。
