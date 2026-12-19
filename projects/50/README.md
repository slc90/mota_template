# 50 层魔塔 Ver 3.0 · Windows 原生版

对应本地 `51.zip` 里的 **H5 版**。在工作区根目录打开 `dist/Tower50/tower50.exe`，或用 `2x.cmd` 看两倍大小的画面。标题页「录像回放」里有前十层和两种完整结局，暂停、拖动进度条、点「从这里继续」即可接手。键位和存档见 [Play.txt](Play.txt)。

## 如何生成本地试玩包

在仓库根目录用 PowerShell 7 运行，需 Windows x64、工作区的 Rust 构建环境和 Python 3.9+。已经解压的试玩包运行时不需要 Rust、Python 或浏览器。

```powershell
./tools/package50.ps1 -Archive "$HOME/Downloads/51.zip"
```

脚本先校验原包，再把运行素材单独导入干净目录，构建 Release 版并检查 51 张地图。三个样例由该程序从 [routes](routes) 重新走出，再从磁盘读回。输出为 `dist/Tower50/` 和 `dist/Tower50-Windows-x64.zip`。重新打包不会把玩家存档、自己导出的录像或 H5 编辑器装进压缩包。依赖缓存齐全时可以加 `-Offline`。

## 在源码目录开发

```powershell
python -X utf8 projects/50/tools/import51.py "$HOME/Downloads/51.zip"
cargo run --locked -p tower50 -- --zoom 2
cargo run --locked -p tower50 -- --check
cargo test --locked -p tower50 --lib --release -- --include-ignored --skip healing_mode
```

程序优先使用可执行文件旁边的 `assets/tower.json`，从 Cargo 启动则回退到 `projects/50/assets/`。程序在所用目录下维护 `saves` 和 `replays`。导入素材、运行存档和完整分发包不放入 Git。

源码使用共享的 `mota::canvas` 画布、网格寻路和 `mota_sim::chronicle` 分支历史。此塔的地图、战斗、特性、商店、机关、事件栈和过场由 `projects/50/src` 下的 Rust 模块处理。没有套用项目 04 的三场景约束，也没有在后台打开 H5 页面。单局历史树上限为 24,576 次操作，旧项目的上限保持不变。

## 复跑路线

```powershell
$game = './dist/Tower50/tower50.exe'
& $game --walk projects/50/routes/first10.walk --shot first10.png --record first10.mtr50 | Out-Host
& $game --replay first10.mtr50 --zoom 2
```

`.walk` 用从 1 开始的 `x,y` 表示点地图，`l r u d` 表示四个方向，`z` 转身，`/2` 选择第二项，`f:4` 使用楼传去 4 层，`i:道具ID` 使用道具。`@11` **检查**是否已到 11 层，不会改楼层。纯文字对话自动确认。`.mtr50` 记录实际动作，不存入可任意指定的角色数值；载入时从头按游戏规则重建各分支。`--check --replay 文件名` 可以无窗口读回检查。

| 正常扣血路线 | 记录的操作数 | 终点 | 生命 | 攻击 / 防御 | 金币 |
| --- | ---: | --- | ---: | ---: | ---: |
| `first10.walk` | 1,371 | 11 层 | 1,330 | 29 / 41 | 207 |
| `pure-ne.walk` | 5,706 | 纯净版 NE | 299 | 441 / 420 | 1,118 |
| `pure-te.walk` | 5,663 | 纯净版 TE | 3,071 | 417 / 403 | 3,340 |
| 特性版 NE | 5,708 | 50 层 | 299 | 441 / 420 | 1,118 |
| 特性版 TE | 5,665 | 50 层 | 3,071 | 417 / 403 | 3,340 |

操作数包括选项、确认和使用道具，并非只算走过的格子。特性版由 `app::tests::feature_mode_routes` 复用两条完整路线：换开局选项，并在 16 层拿圣水后多走左、上两步，等对话能量耗尽再使用楼传。所有表内路线第二问都选「否」。这些是可重现的通关样例，不代表最优解。

## 素材与还原范围

原包 SHA-256 为 `8584c2a75666c5aa104b7ab91cad0c84dc994b82ce6e867dd38fcd68a3151399`。导入器只读取固定清单里的 JSON 数据和媒体文件，不执行包内 JS、服务端或编辑器。正式清单是 MT0 至 MT50，含 0 层；图块按原图集取样，地图可见部分为 11×11，每格 32×32 像素，左上角在 (143, 24)。640×400 的横屏底图下方还有 22 像素信息栏。默认 640×422，用最近邻进行整数放大。

图像、数字字体和音频直接取自所给版本。原作、Flash 和 H5 版的署名见 [Play.txt](Play.txt) 及游戏「关于游戏」。此移植按该档案做本地复现，不推定其他版本或素材的许可。

桌面端重绘文字和菜单，系统字体不同会影响字形和换行。部分动画做了简化，例如四十楼连战用短打击帧表现。统计页区分实际记录与无法追溯的指标。存档、分支和回放面板使用本工程格式，不兼容 H5 存档；不包含网页排行、在线服务、手机触控外壳或编辑器。
