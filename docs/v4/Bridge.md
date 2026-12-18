# 让 Lumi 和玩家走同一套回合

默认启动不开放远程端口。需要助手游玩时，在便携目录以 `night.exe --lumi --headless --silent` 启动，或从仓库根目录运行 `cargo run --release -p project04 --bin night -- --lumi --headless --silent`。研究室换成 `post-explorer`，同时开两者时给第二个进程加 `--port=15842`。

- 默认只监听 `127.0.0.1:15841`。使用 `bevy_brp_mcp` 的 `brp_list_agent_tools` 读目录，随后用 `brp_execute` 传 `port`、`method`、`params`。方法白名单不含通用的写组件、写资源操作；本机其他程序仍可能控制这个进程，结束时记得发 `quit`。
- `--headless` 不开窗口，`--hidden` 隐藏窗口，二者均要求显式启用远程模式。检查渲染时用 `--debug-brp` 替代 `--lumi`，额外提供 `mota/debug_frame`，传 `{"slot":15}` 将当前游戏画布写入工作目录 `.work/p4/f15.png`。槽号 0–40，非桌面截屏。
- 自动存档为 `saves/<槽>/<场景>.mtr`，导出在该槽的 `replays/`。游戏三种入口分别用 `player`、`lumi`、`debug`，研究室分别用 `lab`、`lab-lumi`、`lab-debug`。相同目录、相同入口的两个实例仍共享槽位。

## 看局面、想几条路、真的走

以下每行是一次 `brp_execute` 的参数，前提是独立的助手实例停在标题。示例先开局，比较两种走法，实际只走其中一条，最后导出一小段录像。

```jsonl
{"port":15841,"method":"mota/play","params":{"actions":"scene:0 new","compact":true}}
{"port":15841,"method":"mota/observe","params":{}}
{"port":15841,"method":"mota/compare","params":{"routes":["left right","wait wait"]}}
{"port":15841,"method":"mota/play","params":{"actions":"wait wait","compact":true}}
{"port":15841,"method":"mota/diff","params":{"from":0,"to":2}}
{"port":15841,"method":"mota/play","params":{"actions":"time export back quit","compact":true}}
```

`mota/observe` 完整模式给出当前地图、选格信息、最近一步的事件和 `legal`。每行合法动作由临时指令 `do:序号`、说明和动作 JSON 组成。`do:` 从 0 起，每一步可能重排，不能把旧序号留作长期录像。`compact:true` 只取摘要，`state.missed` 依次指主任务和额外任务已有不可逆损失证据。

`mota/play` 一次最多 512 项，接收空白分隔的指令串或数组。数组中可直接使用 `legal` 返回的动作对象，执行前按当前合法列表重新匹配。`used` 是完成的指令数，`stop` 是停止原因或 null，真实回合看 `state.turn`。比如选格不耗回合，自动行走却可能耗好几回合。中途失败保留此前成功的步骤，不是整批回滚。速度来自批量执行和省去渲染等待，仍按单步结算巡卫、声音等反应。

- 标题：`scene:0`、`new`、`resume`。现场：`up down left right`、`wait`、`undo`、`tab`、`book`、`log`。坐标如 `F7` 只选格，`ok` 或从 1 起的数字选动作，`go:F7` 请求行走。
- 时间机器：`time`、`seek:2`、`branch-` / `branch+`、`run`、`speed`、`log`、`export`、`take`、`back`。对照时 `tab` 跳至另一条的对应时刻。返回的 `time.branch` 从 1 起，文件内部编号从 0 起。
- `mota/compare` 限现场，分别在副本上推演前 8 条 `routes`，每条最多 128 项；不存档、不支持撤回和时间机器。`mota/diff` 比较当前分支指定的两个步号，默认从根到游标。物件差异按所在楼层和持有状态过滤，生命与金币是净变化。

## 用研究室找候选

对 `post-explorer` 发送 `mota/play`，`actions` 为 `desk:scene:0 desk:budget:1 desk:search`。搜索异步进行，用 `mota/observe` 等 `busy:false`，看 `reason`、`counts`、`notice` 和 `rows`。`desk:tab:0` / `1` / `2` 对应前沿、策略、证据；`desk:row:0` 选首行，`desk:play` 打开录像。两次 `desk:pair` 分别指定 A 和 B。场景、预算、页签和行号从 0 起。回放在原进程里，`back` 返回列表；接管后通过暂停页返回标题即回到列表。

想直接拿三关完整报告，用 [批处理入口](Explorer.md) 更简单。研究室和助手并不共享候选路线，前者从任务初态做有界搜索，后者可以接手任一具体现场。
