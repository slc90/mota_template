# 让 Lumi 自己进塔

目标是让搭档坐在另一把椅子上玩。`bevy_brp_mcp` 连接本机的 Bevy Remote Protocol（BRP）端口；它提供工具，游戏提供玩家能读到的地图和能做的动作。通关判断、战损、商店价格、存读档与键鼠共用一套 `Game::act`。是否拿钥匙、该先打谁、何时回头，由玩家自己决定。

## 开一局

在便携包目录选一条运行；源码仓库把 `./duskbell.exe` 换成 `cargo run --locked --`。

```powershell
./duskbell.exe --headless --tower=starter
./duskbell.exe --headless
./duskbell.exe --lumi --silent
```

第一条是两层《拾星塔》，第二条是主塔，都不创建窗口和音频设备。第三条显示游戏窗口，方便一起看。普通双击不启动 BRP。默认端口 `127.0.0.1:15841`，可用 `--port=15843` 替换；同一个塔、同一种身份不要同时开两局，以免互相覆盖存档。

启用 `bevy_brp_mcp`，先调用 `brp_list_agent_tools`，参数 `{"port":15841}`。下列例子每行都是一次 `brp_execute` 的参数，在**没有续存的《拾星塔》**里依次使用：

```jsonl
{"port":15841,"method":"mota/observe"}
{"port":15841,"method":"mota/play","params":{"actions":"1"}}
{"port":15841,"method":"mota/play","params":{"actions":"D10"}}
{"port":15841,"method":"mota/play","params":{"actions":"1 book"}}
{"port":15841,"method":"mota/play","params":{"actions":"back B8 A8 save"}}
```

这段会从标题出发，找魔女、选第一份礼物、打开手册，然后退出手册去拿钥匙并存档。如果第一步以后出现 `Confirm`，已有一局续存；选 `1` 保留，`2` 才会重新开局。不要把后续指令直接发给确认界面。

## 读完再走

看 `screen` 先判断现在是地图还是菜单。地图 `map` 用 `@` 标主角，`at` 给出坐标，`under` 是脚下的原格子。`symbols` 解释当前层符号，`reachable` 只列沿途不用跨过其他物件就能接触的目标，能走到敌人面前不代表一定能打赢。`book` 后的 `battle` 为 `null` 表示破不了防，`safe` 表示当前能否承受损血。

| 动作 | 含义 |
| --- | --- |
| `A1` 到 `K11` | 和鼠标点格一样。只穿过空地，最后一个格子才可能产生消耗 |
| `up down left right` | 一次一个方向，菜单内移动选择 |
| `ok`、`back`、正整数 | 确认或触发脚下事件、返回、按 `options` 中的次序选择（从 1 起） |
| `book fly guide` | 手册、已到达楼层、指南。`fly 2` 表示打开飞楼再选二楼 |
| `eat undo save load loss mute` | 吃面包、撤回、手动存读、切换战损、静音 |

`actions` 用空格隔开，每批 1–64 个动作。`performed` 是已经完成的指令数，`blocked` 是遇阻的首条指令，原因看 `notice`。遇阻就停止，**成功的前缀会保留**。进入新楼层、选择礼物、读档这些分支建议分批操作，按返回的 `options` 继续。

普通玩家进度在 `saves/`，Lumi 在 `saves/lumi/`；其他塔在 `saves/tower-<塔名>/` 下照此分开。玩家端只注册 `mota/observe`、`mota/play`、`rpc.discover`、`brp_extras/agent_tools`，后两者用于发现接口。不开查看器、不查未到达的楼层、不读写 ECS 数值。玩家在地图上发送 `back 5 4` 可经暂停、标题退出；若在其他页面先观察菜单。退出游戏后停用 MCP 服务。

## 做开发时再开调试权限

```powershell
./duskbell.exe --debug-brp --hidden --port=15842
```

开发模式保留 Bevy 调试方法，存档再分到 `lumi/debug/`。`--hidden` 创建不可见、无声的图形窗口；只查逻辑用 `--headless` 即可。服务只监听本机，不要转发或对外开放。调试程序启动后可用 `brp_execute`：

```jsonl
{"port":15842,"method":"mota/debug_frame","params":{"action":"view"}}
{"port":15842,"method":"mota/debug_frame","params":{"action":"H7"}}
{"port":15842,"method":"mota/debug_frame","params":{"action":"back"}}
{"port":15842,"method":"mota/play","params":{"actions":"5"}}
```

前三条从标题进入查看器，查看主塔一楼魔女，再返回标题；每次覆盖游戏目录的 `.work/viewport.png`，需要留图就在下一次调用前复制。`action` 可省略，`hover` 可传坐标。保存的是上传给 Bevy 的游戏画布，不是桌面截图。最后一条退出调试版，注意这里的标题比玩家版多一个「塔楼查看器」。

## 试玩手记（含结局名）

第一次爬完主塔，后半程堆防御的收益太高。我调整了敌人和补给，也修了二楼和五楼的路线。下面是平衡版 `dusk-2` 的实际玩家操作记录，两次结局共享前面的旅程：

| 结局 | 步数 | 战斗 | 回声 | 剩余生命 |
| --- | ---: | ---: | ---: | ---: |
| 晚风里的约定 | 1504 | 113 | 2/3 | 171 |
| 明天，也请来喝茶 | 1523 | 113 | 3/3 | 331 |

最后一战损失 1080 生命。第一次敲钟以后，我读回之前的手动档，飞去十楼找回第三段回声，再上楼敲钟。两层《拾星塔》也用同一个玩家接口走到了「星光入瓶」：66 步、5 战，剩余 110 生命。这些是实际选过的路线，不是最优解。
