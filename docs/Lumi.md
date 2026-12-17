# 让 Lumi 进塔，再一起看回放

让 Lumi 一格一格用远程鼠标点，主要的等待发生在「观察、决定、发命令、等结果」这一轮往返里。现在可以一次提交一段已经想好的路线。玩家角色仍遵守和键鼠相同的寻路、战斗和购买规则，回放再按适合人看的速度播放。

## 开一局

在便携包目录运行下面任意一条。源码目录下把 `./duskbell.exe` 换成 `cargo run --locked --`。

```powershell
./duskbell.exe --headless --tower=trials
./duskbell.exe --headless
./duskbell.exe --lumi --silent
```

前两条分别打开回声试场和主塔，不创建游戏窗口或音频设备。第三条显示窗口，适合一起看。普通双击不启动远程服务。默认地址 `127.0.0.1:15841`，可用 `--port=15843` 指定其他端口。不要在同一塔用同一身份并行写两份进度。

启用 `bevy_brp_mcp`，先调用 `brp_list_agent_tools`，参数 `{"port":15841}`。以下每行是一次 `brp_execute` 的参数。用第一条命令启动《回声试场》，从标题开始：

```jsonl
{"port":15841,"method":"mota/observe"}
{"port":15841,"method":"mota/play","params":{"actions":"1"}}
```

先看 `screen`。若是 `Confirm` 说明已有续存，选 `1` 保留并返回标题，`2` 才会重新开局。以下路线从新局 `Play` 的 F10 出发：

```jsonl
{"port":15841,"method":"mota/play","params":{"actions":"F9 F8 F7 H7 J7 J5 J4 D7 B7 B5 B4 D3 F3 F1","compact":true}}
{"port":15841,"method":"mota/observe"}
{"port":15841,"method":"mota/play","params":{"actions":"F5"}}
{"port":15841,"method":"mota/play","params":{"actions":"time seek:14 fork D9 B9 record","compact":true}}
```

第一批收下一枚铜片并上到二楼。第三行直穿桥心，损失一半生命。最后一批回到上楼时的节点 14，从左边走，再导出两条分支。`notice` 给出 `.mtr` 路径；换到同一目录下的普通游戏，选好塔，从「回放收藏」就能找到。

## 几时继续，几时停下来想

`map` 里 `@` 表示勇者，`at` 是坐标，`under` 是脚下的格子；`symbols` 解释符号。`reachable` 是沿空地能靠近的目标，能靠近不代表能够承担步损或战损。`danger` 列出危险格；`loss_critical_saving` 在地图上给出 `[损血, 临界加攻, 临界减伤]`，在手册中提供更详细的战斗报告。看 `need`、`lethal` 和 `safe`，再决定要不要冒险。

| 操作 | 作用 |
|---|---|
| `A1` 至 `K11`，`up down left right` | 点击坐标或逐格走。路过的空地也会产生步损和事件 |
| `ok back`，正整数 | 确认、返回，或按 `options` 中从 1 起的次序选项 |
| `book fly eat guide` | 手册、飞楼、面包、指南。手册中 `册2` 选第二项，`back` 退出 |
| `undo redo save load loss details` | 撤回、重做、存读档、战损和临界显示 |
| `time record` | 当前旅程的时间机器、导出整份记录 |
| `home end seek:14 left right tab` | 回看时跳转、步进、换分支，`time` 响应中可看节点及分支数 |
| `toggle up down fork back` | 播放暂停、变速、接管当前节点、离开预览 |

`actions` 用空格分隔，单批 1–512 项。看 `performed` 确认执行数量；`blocked` 是被拒绝的第一项，**已完成的前缀保留**。遇到未看过的楼层、对话、商店，建议分批。确定路线后用 `compact:true` 只取简报，下一次想看地图再观察。

`engine_us` 从进入批处理计到进度写回为止，不包含组装返回数据、MCP 通信、画面和玩家思考。一次试场实跑，48 条指令在游戏内计为 5434 微秒；这个数字不是端到端通关耗时。

普通 BRP 玩家不能走查看器、收藏库入口，也没有改数值接口。主塔玩家进度在 `saves/`，Lumi 在 `saves/lumi/`；其他塔分到 `saves/tower-<ID>/`。默认工程下，普通 BRP 玩家在地图界面发 `back 7 5` 可经暂停、标题退出；界面或插件有变化先核对 `options`。用完关闭 MCP 服务。

## 调试时才需要的画面接口

```powershell
./viewer.exe --debug-brp --hidden --tower=trials --port=15842
```

`--hidden` 创建不可见的静音图形窗口。调试模式保留 Bevy 调试方法，存档再隔离到 `lumi/debug/`，端口只供本机使用。`mota/play` 有意不操作查看器；查看器的调试入口是 `mota/debug_frame`。先发现工具，再用以下参数分别执行：

```jsonl
{"port":15842,"method":"mota/debug_frame","params":{"action":"find:2:g"}}
{"port":15842,"method":"mota/debug_frame","params":{"action":"jump:1"}}
{"port":15842,"method":"mota/debug_frame","params":{"action":"quit"}}
```

第一条查裂斧兽，第二条跳到它在三楼的引用位置，最后一条退出独立查看器。每次取帧覆盖游戏目录的 `.work/viewport.png`，要留图先复制。`action` 可省略，游戏地图中 `hover` 可传坐标。得到的是 Bevy 显示的游戏画布，不捕获个人桌面。

## 随包的实玩记录（含结局名）

| 记录 | 结局 | 步数 | 战斗 | 余血 |
|---|---|---:|---:|---:|
| `Lumi-Dusk` | 晚风里的约定 · 2/3 | 1526 | 124 | 1466 |
| `Lumi-Dusk` | 明天，也请来喝茶 · 3/3 | 1551 | 124 | 1466 |
| `Lumi-Echo` | 满座 · 3/3 | 127 | 16 | 376 |
| `Lumi-Star` | 星光入瓶 | 128 | 8 | 254 |

主塔两条路线共用同一份 `.mtr`。我在塔顶发现还少一段回声，回去补齐后又敲了一次钟。切换结局不需要重新打那 124 场。
