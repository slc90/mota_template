# 只读策略分析

`strategy` 提供三个返回 `serde_json::Value` 的纯调用入口。传入同项目、同版本的已验证快照。无需 UI、时间线或 BRP 资源。若要做保密开发，只用 `observe(..., true)`、`compare` 和 `diff`，不要把完整快照、规则错误或跟踪日志拼回结果。

## 观察 `observe(p: &Project, r: &Run, compact: bool)`

紧凑模式只给 `floor`（从 1 开始）、`at`（左上 A1）、`hp/atk/def/matk/mdef/gold/keys/level/xp/energy`、累计 `steps/fights`、`shop/dialog/ended` 标记及当前 `choices` 数量。攻防是含装备和准备技能的有效值。不会返回名称、文本、选项内容、规则或私有状态。

完整模式另含当前地图 `name`、`rows`、`targets`、英雄原始 `hero` 和已访问的地图号 `visited`。网格自上而下，每行从左至右；与加载器的图集顺序一致，玩家位置覆盖为 `*`：

```text
.#,:^~/O_o@><NM*YBybpadsrqf12345ABCDEFGHIJKL?X+!
```

`targets` 列当前地图的目标及压板，每项含坐标 `at`、图集号 `id`、`direct` 和 `blocked`。`direct` 只判断能否沿空地到达交互位置，不表示交互一定成功。按 `direct == true && blocked == null` 筛选常规候选。阻挡码包括 `path`、`dialog`、`shop`、`pick`、`yellow_key`、`blue_key`、`barrier`、`push`、`terrain_lethal`、`armor`、`lethal`。地形 `loss` 是单次消耗；敌人的 `battle` 给出 `safe/loss/need/rounds/critical/saving/benefit`。`loss=null` 为未破防，`critical` 代表减回合所需增攻，不保证省血；`saving` 与防御 +1 的 `benefit` 可为负。

观察不触发规则，不读取地图初始隐藏布局。推物只看当前可见落点、起点与寻路方向，不能确认特殊禁推位。途中触发、项目守卫或未装配能力可能改变可达性，实战以 `Rules::turn` 为准。

## 分支 `compare<S: State>(p: &Project, rules: &Rules<S>, start: &Snapshot<S>, routes: &[String])`

每条字符串是独立路线，以空白分隔；命令里的数字均从 **1** 开始。示例只说明格式，不预设地图或目标：

```text
A1 B2 use:1 C3
D4 buy:1 back fly:1
skip choose:1
```

- 坐标是当前地图目标，执行一次完整寻路事务，不是逐格输入。`buy:n`、`use:n`、`fly:n`、`choose:n` 分别购买、使用背包、飞往已访问地图、选择当前分支。`back` 离开商店，`skip` 只确认当前无选项对话。
- 每条路线克隆同一 `start`；可执行动作以及自动确认均走真实 `rules.turn`。无选项对话自动确认，包括路线开头和末尾；显式 `skip` 优先。遇到分歧，仅在下一条是 `choose:n` 时继续，否则停在 `choice`。不替玩家作选择，不自动离店。
- 最多 16 条，单条最多 4096 UTF-8 字节、128 个显式命令、另加 32 次自动确认。超过上限分别见 `omitted`、`byte_limit`、`step_limit`、`dialog_limit`。不会回显用户输入。
- 以**起始快照**的访问标记为边界，飞行和出口不会向未访问地图推演。若自定义规则自行重定位到边界外，丢弃该回合并报 `unseen`。分析器不查看未访问房间内容；快照本身按引擎要求整体克隆；注入的规则仍需遵守项目的纯事务与信息边界约定，本模块不是对任意回调的沙箱。

返回 `start` 紧凑观察、同序 `routes` 和 `omitted`。正常分支包含：

|字段|含义|
|---|---|
|`stop/used/auto/pending`|停止码、成功命令数、成功自动确认数、是否还有未执行输入。`complete` 表示输入耗尽，`ended` 仅表示终止，不推断胜败。|
|`end/delta`|最后成功提交的模拟状态摘要、相对起点差值。失败动作不落地。|
|`min_hp`|起点及成功事务结束时的最低生命，可能高于升级、治疗前的瞬时最低值。|
|`gold_in/gold_out`|按每次事务净变化分别累加，不能拆分同一事务内部的收支。|
|`battles`|目标战斗的 `step/id/estimate/hint/resolved`；`resolved` 以战斗计数增长为准，未通过也能看到临界与建议。|
|`estimated_loss`|仅累计已解决目标的回合前战损预估，不含地形和额外规则伤害。途中属性变动或自定义结算会带来偏差。|

`stop` 使用固定技术码，不透传错误。`rule` 表示规则拒绝，具体障碍码是从公开状态推断的可能原因。`hint` 依次提示检查破防、正收益攻击临界、防御、恢复或规避、魔防、零损；不是自动推荐最优解。比較路线时先检查 `stop` 和 `pending`，再比较相同目标下的生命余量、净支出和成长，避免把中途受阻误当作低损方案。

## 节点差 `diff(a: &Run, b: &Run)`

不要求祖先关系。数值按 `b − a`，`net_hp_loss` 采用相反符号，正数表示净失血。`atk/def/matk/mdef` 为有效差，`base` 为同顺序基础差；`xp` 为等级内余量，需结合 `level`。`flight/owned/equipped/stance` 给出前后值。`from/to` 为 `[地图号, 格索引]`，地图号从 1 起，格索引从 0 起按行排列。

`rooms` 仅列两个节点都访问过的房间中可见图块变化的 `cells` 索引，访问状态不同只报 `visited`，分支报告还会去掉访问标记变化。`Run` 未保存历史总战损，因此 `battle_loss=null`；可比较 `fights`、`net_hp_loss` 和资源差，但不能从节点差反推治疗前总战损。需要分解时从共同起点调用 `compare`。
