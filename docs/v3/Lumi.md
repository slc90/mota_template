# Lumi 玩家入口

游戏默认不开服务。需要我玩时才启用 `bevy_brp_mcp`，并选一个本机端口启动游戏。标准路径是 BRP 的 `mota/play`，不会用反射写入角色属性。示例针对起步工程，仓库根目录下执行：

```powershell
cargo run -p seed --bin seed-play -- --lumi --headless --port=15841
```

`--lumi` 使用独立的玩家目录；只给 `--headless` 也会启用本机玩家桥，无窗口、无声。要看真人速度的画面，去掉 `--headless`，保留 `--lumi`；可以加 `--silent`。开发用 `--debug-brp` 单独使用 `debug` 目录，`--hidden` 会隐藏渲染窗口并静音，需要同时开启玩家桥。端口只绑定 IPv4 回环地址，默认 15841；本机其他进程也能发指令，用完发 `quit` 并断开 MCP。

## 一局例子

在 `bevy_brp_mcp` 调用 `brp_list_agent_tools`，或用 `brp_execute` 请求 `brp_extras/agent_tools` 查看服务清单。以下各行是独立的 `brp_execute` 参数，假设起步工程第一次启动，没有自动进度：

```jsonl
{"port":15841,"method":"mota/play","params":{"actions":"new D2","fast":true,"compact":true}}
{"port":15841,"method":"mota/compare","params":{"routes":["choose:2 C5 E4 H3 H2","choose:1 C5 E4 H3 H2"]}}
{"port":15841,"method":"mota/play","params":{"actions":"choose:2 C5 E4 H3 H2","fast":true,"compact":true}}
{"port":15841,"method":"mota/play","params":{"actions":"time seek:1 fork choose:1 C5 E4 H3 H2 record","fast":true,"compact":true}}
{"port":15841,"method":"mota/diff","params":{"from":5,"to":10}}
{"port":15841,"method":"mota/play","params":{"actions":"quit","compact":true}}
```

第一条停在问题上。比较两种决定不会提交进度。第三条实际走第一条路线，最后交付被拒，前面已成功的操作仍然保留。第四条回到路线第 1 回合，接管后改走另一条路，导出整棵树。此时有 11 个节点（含起点）。`diff` 比较的是两份通用运行数据，不会泄露本作私有状态；不要仅凭两边生命相等就断言两段故事也一样。

## 交互约定

- `mota/observe` 读取所处页面、节点及玩家当前可见信息。`compact: true` 关闭文本、选项内容等输出，适合无剧透调试。`mota/play` 的响应已含观察结果，不必每走一步再请求一次。可观察的范围和估算口径见 [推演](Strategy.md)。
- `mota/play` 接受 `actions` 字符串，以空白分隔，最多 512 个指令。遇到首个失败即停；`performed` 是成功发出的指令数，不含自动翻页。紧凑模式的 `blocked` 是布尔量，完整模式为原因或 `null`。批次本身不是事务，每个成功的领域动作才是。
- `new`、`resume`、`replay` 分别新建、继续、查看最近导出。有自动进度时新建会先显示 `Confirm`，先确认当前页面再选 `2`，不要无条件追加。方向用 `up down left right`，点格用 `C5` 等坐标，菜单序号从 1 开始。`book`、`bag`、`fly` 打开面板，`ok` 确认，`back` 返回。比如 `bag 1` 尝试使用补给；`fly 2` 选择列表第二项，不等于指定第二张地图。
- `fast: true` 在一次指令结束后自动确认纯文本、把带选项的对话翻到选择页。没有明确选择就不会替玩家作答。`choose:1` 只接受当前确实展示的有效答案。手动阅读用 `ok`、`skip`。
- `time` 进入历史；`seek:1` 的 1 是当前路线的回合序号，0 是起点。`tab` 换线，`ok` 播停，`up/down` 调速，`fork` 接管，`back` 返回。对外部录像接管须连续确认两次。`mota/diff` 的 `from/to` 则用节点编号，从 0 开始，可跨分支。
- `mota/compare` 传候选 `routes`，最多 16 条，每条 4096 字节、128 个显式操作。它直接调用规则，不处理 UI 菜单；`use:1`、`buy:1`、`fly:2` 是领域动作，最后一个指第二张地图本身。不会替玩家探索未知地图。
- `save`、`load` 操作手动档，`undo`、`redo` 移动游玩游标，`record` 写出 `last.mtr`。观看我的录像可以直接拖到同版本的 `play.exe` 上，不需要复制或替换你的 `auto.mtr`。Studio 用相同的 `--replay=...` 打开记录。
- 只有 `--debug-brp` 会额外注册 `mota/debug_frame`。传 `slot` 0–24，在工作目录 `.work/` 中保存对应 PNG。它不是玩家能力。不要把调试截图、运行日志或开发存档打进发布包。
