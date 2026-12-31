# 生成新塔

`cargo-generate.toml` 仅对 `project.md` 展开游戏标题。`project.rhai` 写入工程标识与标题。`finish.ps1` 替换首页并裁掉 `AGENTS.md` 末尾的样板资料，为新目录初始化 Git 并启用 `.githooks`。使用 `--init` 时保留当前目录的 Git 设置。

维护开发约定时修改根目录的 `AGENTS.md`，将样板仓库独有的导航放在最后的“样板资料”小节。生成结束后整个脚本目录会被移除。
