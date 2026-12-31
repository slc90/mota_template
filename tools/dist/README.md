# mota_dist · 游戏发布

在工作区根目录运行 `cargo dist`，默认输出到 `target/release/`。也可以运行 `cargo dist "D:\游戏\我的魔塔"`。相对路径从执行命令的目录算起。

- `src/main.rs` 使用与 Viewer 相同的素材检查。检查通过后单独构建关闭开发功能的 Release 版 Player，从 Cargo 的构建结果取得可执行文件路径。
- `src/copy.rs` 逐块比较同名文件，只复制新增或内容有变化的文件。输出目录下的其他文件保持原样。

自定义目录中只需 `Player.exe` 及其旁边的 `assets/`。发布时请关闭正在使用该目录的游戏，以便更新可执行文件。
