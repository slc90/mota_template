# Bevy 魔塔样板

## 《50 层魔塔》Ver 3.0 · 本地移植

仓库不含这座塔的素材、地图或便携包。请自备匹配版本的 `51.zip`，按[构建说明](projects/50/README.md)在本地生成试玩包。

运行 `dist/Tower50/tower50.exe`，原生画面为 640×422。需要放大就用同目录的 `2x.cmd`。标题页选「录像回放」可看前十层或两个结局，暂停后按 Esc 就能接手。见[试玩说明](projects/50/Play.txt)。

## 第四阶段《夜班快递》

**先开 `dist/Project04/night.exe` 玩一局。** 主塔「末班邮船」有三层，另有「超重行李」「饼干失踪案」两个独立试场。点地图选格，再点右侧动作；U 撤回，T 打开时间机器。完整 [试玩说明](docs/v4/Play.txt) 不透露解法。便携包为 `dist/Project04-Windows-x64.zip`，解压到可写目录即可运行。

玩过再开 **`post-explorer.exe` 路线研究室**。选标准档，搜索，挑两条成绩分别按 T，然后用 Tab 切换两次派送到达同一处的现场。只想看录像，可以把 `examples/Lumi.mtr` 或 `examples/Fork.mtr` 拖到游戏程序上，按空格播放。后者还能用上下键看两条分支。

## 这次想解决什么

同一把锁只检查钥匙能否匹配，钥匙的来路由另一些规则处理。关卡作者只需要安排物件和局部条件，让不同走法都能抵达同一处。接下来的地图只做一次，玩家自己的背包、花费和现场变化继续生效。研究室负责找出可以实际重演的路线，看看这些走法之间有没有值得做的取舍。

- [规则怎样拼出玩法](docs/v4/Rules.md) · [时间机器](docs/v4/Time.md) · [路线研究室与实测记录](docs/v4/Explorer.md)
- [创建场景（含解法）](docs/v4/Authoring.md) · [通用搜索内核](docs/v4/Search.md) · [助手游玩接口](docs/v4/Bridge.md)
- 共用层：[网格](crates/grid)、[局部规则与分支历史](crates/sim)、[搜索](crates/explorer)、[Bevy 画布](crates/mota/src/canvas.rs)。[项目 04](projects/04) 自己定义任务、关卡、表现与估价，图像和声音的生成源码保留在 [tools](projects/04/tools)。

```powershell
cargo run --release -p project04 --bin night
cargo run --release -p project04 --bin post-explorer
cargo run --release -p project04 --bin post-explorer -- --batch --budget=1
pwsh -File tools/package4.ps1
```

`night.mota` 是第 4 版格式的工程清单，由上述两个程序自动读取，不用第三阶段的 Studio 打开。优先读程序旁的 `assets/`，从源码运行时回落到 `projects/04/`。存档在工程的 `saves/`，路线报告在 `explorations/`。旧项目的入口和存档各自保留。

---

# Bevy 魔塔样板 · 第三阶段

第三阶段请先开 `dist/Project03/play.exe`。**`studio.exe` 是只读工程查看器，会直接展示全部地图与文本。** 无剧透按键表在 [Play.txt](docs/v3/Play.txt)。完整便携包是 `dist/Project03-Windows-x64.zip`，解压到可写目录即可玩；存档、录像和发布产物不进 Git。

## 从源码运行

仓库是 Rust 2024 工作区。新作、起步工程各自依赖 [mota 公共库](crates/mota/src/lib.rs)，互不依赖。旧工程保留原有玩法、数据和存档，只复用公共寻路。默认 `cargo run` 仍是旧工程，新项目要写明包名：

```powershell
cargo run -p project03 --bin play
cargo run -p project03 --bin studio
cargo run -p seed --bin seed-play
cargo run -p seed --bin seed-studio
```

在 Windows x64 的 PowerShell 7 里运行 `./tools/package3.ps1` 生成新作便携目录与压缩包，依赖已缓存时可加 `-Offline`。脚本按 Git 跟踪的资源清单打包，新增资源先纳入版本库。游戏和查看器共享旁边的 `assets`，无需从别的塔复制文件。程序需要可用的中文字体；`--silent` 静音。双击运行不开放远程接口。

## 创作入口

| 想做什么 | 从这里读 |
| --- | --- |
| 从一张图开始，写自己的工程 | [花园邮差：建工程与地图符号](docs/v3/Create.md) |
| 理解一次操作何时提交，怎样管理故事状态 | [回合、作用域与 Bevy 装配](docs/v3/Architecture.md) |
| 配置战斗阶段、装备、成长和临界收益 | [战斗与养成](docs/v3/Battle.md) |
| 查看地图连接、数据引用与实际事件 | [Studio](docs/v3/Studio.md) |
| 快速游玩、让人接管或回看 | [Lumi 玩家桥](docs/v3/Lumi.md) · [可见范围与策略推演](docs/v3/Strategy.md) |

`.mota` 为项目数据入口。把第三版工程文件拖到 `studio.exe` 或传 `--project=文件路径` 即可查看；工程 ID 不匹配时只浏览数据。运行本作的专属规则和读取 `.mtr` 需要对应版本的配套程序。旧版工程、存档与查看器继续成套使用，不做原地迁移。

---

# 暮钟塔 · Duskbell 0.2

城里的人已经吃了三次晚餐，暮钟却还没响。公主在塔顶等你，魔女在一楼等你，商猫只等你掏钱。

这是一个 Bevy 魔塔样板，同一工程里有三座可以从头玩到结局的塔。《暮钟塔》有十二层、三章、两个结局，适合慢慢规划路线。《拾星塔》只有两层，拿来改一座新塔最方便。《回声试场》用三层楼演示新机制：一楼看坚固和破甲，二楼试试夹击，三楼拆掉援军。

## 从哪里开始？

Windows x64 便携包解压到可写目录，保留程序和 `assets` 的相对位置。玩游戏和看工程都不用安装 Rust 或 Python。

| 双击 | 打开 |
|---|---|
| `duskbell.exe` | 暮钟塔。标题「切换塔楼」能进其他两座塔，各自续存 |
| `viewer.exe` | 独立工程查看器。能看到还没走到的楼层，小心剧透 |
| `Trials.cmd`、`Starter.cmd` | 直接进回声试场、拾星塔的标题 |
| `EchoReplay.cmd` | 看 Lumi 在二楼踩中夹击，或换条路绕过去 |
| `Replay.cmd`、`StarReplay.cmd` | 主塔双结局回放、拾星塔回放 |
| `Silent.cmd` | 不开音频设备，静音进游戏 |

**第一次试新版，推荐打开 `EchoReplay.cmd`。** 空格暂停，点进度条第一个金点，切到二楼入口。按 `Tab` 换分支，再按 `→` 看看这一步花了多少血。想自己走就点「接着玩」。只看不改档，接管外部回放会要求再次确认。详见[时间机器](docs/Timeline.md)。

## 一颗宝石能省多少血？

主塔一楼，鼠标指到 E5 的露团。勇者攻击 12，露团防御 3、生命 28，一刀打 9，需要四刀，挨三下反击，共损 18。只要再加 1 攻，三刀就能赢，少损 6。地图上方的 `+1` 就是这个临界点。按 `X` 可以同时比较加攻和加防的收益。

![一楼落日门廊：青色光点是路线，右上角显示露团的损血、临界点和防御收益](docs/first.png)

| 操作 | 键鼠 |
|---|---|
| 移动与互动 | 方向键 / WASD 或左键点目标。站在楼梯上按确认可折返 |
| 确认、返回 | Enter / C / 空格，Esc / 右键；地图上 Esc 暂停 |
| 怪物手册、战损、临界 | X（也可用 B）；L 开关损血，V 开关临界和破防差值 |
| 楼层飞行、吃面包 | G / F 选到过的楼层，E / H 吃面包 |
| 撤回、重做 | U / Z / 退格撤回，Y 重做。走另一条路，旧分支还在 |
| 时间机器、导出 | T 回看，P 导出。标题按 T 看本塔的收藏 |
| 存读、帮助、查看器、静音 | F5 存、F9 读，F1 指南，F2 塔内查看器，M 静音 |

进度自动写入 `saves/`。重新启程前可用 F5 单独保留手动档。换版本想带走旧档，先备份，再把旧版 `saves/` 复制到新包的空存档目录；已有进度时不要直接覆盖。没有历史记录的旧档，从载入的位置开始记。

## 从地图找到一只怪物

打开 `viewer.exe`，点右上角「切塔」选回声试场，再选三楼「最后一排」。点 F7 的裂斧兽，右侧会列出战损和支援数。点「查资料」，在怪物页点右侧的另一条引用，就能回到一楼的同种敌人。想看配乐或事件，选相应楼层即可。查看器的草稿只导出副本，不覆盖源地图。

![回声试场三楼：选中 F7，右侧能读到怪物属性、支援数、公共事件和交互点](docs/viewer.png)

工程入口是 `assets/Duskbell.mota`。八张 JSON 数据表登记角色、怪物、道具、装备、状态、商店、事件和素材。随包有 26 种怪物、17 种道具、111 条素材记录。像素图集、标题远景、音乐与音效均为本项目原创，生成源码保存在仓库的 `tools/`。美术参考经典魔塔的格子尺寸和辨识习惯，没有抽取经典游戏的原图或配乐。

## 继续做一座塔

- [从拾星塔改出新塔](docs/Template.md) · [工程文件和数据表](docs/Project.md) · [查看器](docs/Viewer.md)
- [战斗与临界值](docs/Combat.md) · [回放与存档](docs/Timeline.md) · [Lumi 的批量玩法和实玩路线](docs/Lumi.md)
- [Core 与 Bevy 插件](docs/Architecture.md)：用一条新步损规则说明地图、实战和回放如何配合。

源码使用 Rust 2024、Bevy 0.20.1，依赖版本已锁定。仓库根目录可执行：

```powershell
cargo run --locked -- --tower=trials --silent
cargo run --locked --bin viewer -- --silent
pwsh -File tools/package.ps1
```

最后一行生成 `dist/Duskbell2/` 和 `dist/Duskbell2-Windows-x64.zip`，已有完整依赖缓存可加 `-Offline`。便携包有自己的 `assets` 副本。程序启动失败先看 `duskbell.log`；缺少中文字体时可以提供有权使用的 `assets/font.ttf`。
