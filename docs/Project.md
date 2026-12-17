# 工程与文件型数据库 · 格式 1

默认入口是 [`assets/Duskbell.mota`](../assets/Duskbell.mota)。`.mota`、塔文件、楼层和数据表都是 UTF-8 JSON。第一次创作可直接跟着 [《拾星塔》改造示例](Template.md) 操作。

```powershell
.\Viewer.exe .\assets\Duskbell.mota
.\duskbell.exe --project=.\assets\Duskbell.mota --tower=starter
```

也可把任意 `.mota` 拖到 `Viewer.exe`，再点 **切塔**。游戏省略 `--tower` 时加载默认塔；游戏内按 `F2` 打开嵌入查看器。操作详见 [Viewer.md](Viewer.md)。

**工程内部所有资源路径都从所选 `.mota` 的父目录算起**，不是从程序目录、塔文件目录或数据表目录算起。默认是 `assets/`。例如打开 `Garden/Garden.mota`，`"database/enemies.json"` 指 `Garden/database/enemies.json`，楼层 ID `gate` 指 `Garden/floors/gate.json`。路径使用 `/`，不用绝对路径、反斜杠或 `..`。移动工程时请连同楼层、表、PNG 和 `audio/` 一起移动；单独复制入口不会复制资源。

## 工程清单

|字段|约定|
|---|---|
|`format`|整数 `1`，表示文件格式版本。|
|`title`、`version`|非空字符串，表示工程名与发布版本，不决定存档兼容性。|
|`towers`、`default`|塔 ID → 塔文件路径；默认塔必须已登记。内置 `tower`、`starter`、`trials`。|
|`plugins`|内置插件 ID 数组：`combat` 战斗、`story` 剧情、`inventory` 道具、`music` 音频、`history` 时间线。未知或重复 ID 报错。|
|`database`|下面八张表的键 → 各自的 JSON 路径。同一工程内所有塔共用这组表。|

普通 ID 只用英文字母、数字、`_` 和 `-`。键区分大小写，不可重复；同一塔的楼层 ID 不能只差大小写。显示名可改，已被引用的 ID 不要随意复用。共用同一个楼层 ID 就是共用同一个文件。

## 塔文件与存档

以 [starter.json](../assets/starter.json) 为例。每座塔独立配置，不继承 `tower.json`。

- `title`、`subtitle` 是塔名和副标题。`floors` 按爬塔顺序列出楼层 ID；`chapters` 和 `themes` 一一对应，各 1–3 项。`shop_id` 默认 `standard`。
- `start` 必填 `hp`（正整数）、`atk`、`def`、`gold` 和 `keys`（黄、蓝、红三项）。`pick bread bell sword shield matk mdef poison weak curse` 可省略，默认为 0。数值使用非负 32 位有符号整数。装备计数不会再次叠加属性，起始攻防填实际总值。
- `finale.relic` 覆盖本塔 `*` 的显示名，`hint` 是说明；`scene`、`action`、`log`、`back` 依次是终点对话标题、确认按钮、完成记录和回塔选项。`ending` 与 `complete` 都是 `[标题,正文]`，收集计数仍叫 `bell`。
- **塔文件的 `version` 才是存档兼容标识。** 重排楼层、更换符号含义或大改进度规则后请换版本。原版两塔保留 `dusk-2` 和 `starter-1`，旧档新增属性补零。

迁移旧塔时，先补全原先从主塔继承的字段。把内嵌 `items`、`enemies` 分别移入共享表，把原 `shop` 数组放到 `shops.json` 的商店 ID 下，改用 `shop_id` 引用。删掉塔内旧的三个表字段，再在 `.mota` 的 `towers` 中登记。两塔需要不同商品时用不同的商店 ID；若同一怪物符号要用不同数值，换一个符号或拆成独立工程。

## 八张表

[示例目录](../assets/database/)中，每张表都是以 ID 为键的对象。敌人与道具用**单个地图字符**作 ID，不能互相冲突，不能用空白、控制字符或场景保留符号 `.#/@<>WPYBRMXx^~`。

|表|记录格式与约定|
|---|---|
|`enemies`|`[名称,角色列,生命,攻击,防御,金币,技能]`。生命为正，其他数值非负。技能如 `防反+首领`、`先攻+连击:2`，详见 [Combat.md](Combat.md)。|
|`items`|`[名称,图块列,效果,数量]`，例如 `"+":["魔攻晶石",32,"matk",3]`。|
|`shops`|每个商店有 1–5 项商品，顺序即货架位置。每项在道具四元组后加非负基础价格，例如 `["黄钥匙",14,"yellow",1,9]`。买攻击或防御共用涨价次数，每次加 4 金币。|
|`actors`|`{name,symbol,index,desc}`。`@ W P M` 对应角色列 0–3。|
|`equipment`|`{name,item,desc}`。`item` 引用道具符号，其效果须与装备 ID `sword` 或 `shield` 相同。加成数值在道具表配置。|
|`statuses`|`poison weak curse` 的 `{name,desc}`。改描述不会改变战斗公式。|
|`events`|公共事件 ID → 事件对象，楼层引用 ID。|
|`assets`|素材 ID → `{name,kind,index,path,source,license}`。|

道具、商品、事件奖励共用效果名 `hp atk def matk mdef gold yellow blue red pick bread sword shield bell cure`。数量为正整数；剑盾同时增加装备计数和属性，`cure` 清除全部三种异常，约定数量写 `1`。

## 楼层事件与配乐

楼层可加 `"bgm":"tide"` 覆盖章节配乐，省略或空字符串沿用 `themes[zone]`。`events` 将位置映射到公共事件 ID，如 `"events":{"enter":"dawn","F3":"oath"}`，这里要求 F3 是敌人。

|事件的 `when`|楼层 `events` 的键|触发时机|
|---|---|---|
|`arrive`|`enter`|进入楼层，包括新游戏的首层。|
|`step`|如 `D4`|走到该格，自动寻路途中经过也算。建议放在可走的空地。|
|`battle`|敌人格坐标|主动挑战该格并获胜后。|
|`pickup`|道具格坐标|拾取该格道具后。|

坐标用大写 A–K 和行号 1–11，每个位置只能挂一个事件。事件对象必填 `name`、`when`、`text`。`once` 默认 `true`，按楼层、位置和事件 ID 分别记忆；设为 `false` 时注意重复领奖。无奖励时同时省略 `effect` 和 `amount`。可选 `cue` 填 `se` 音效 ID，不填路径。示例见 [events.json](../assets/database/events.json) 与 [试场一楼](../assets/floors/t1.json)。

## 替换素材

- 图集每格 32×32，`index` 为从 0 起的列号。`cast.png` 为 30 列、两帧（960×64）；`tiles.png` 为 64 列、每章两帧（2048×192）。`kind` 分别为 `cast`、`tile`。背景 `twilight.png` 为 `background`，原生 640×400。添加图块不会自动定义新效果。
- 内置 `bgm` 为 `tea dusk tide crown`；`se` 为 `bell deny door hit key pick shop stairs step talk undo win`。背景和音频 `index` 为 0。音频 ID 对应 `audio/<ID>.wav`，示例为 22050 Hz、16 位单声道。加曲时先放入 WAV、登记素材，再引用 ID。
- 原创素材在 `source` 标出生成脚本，`license` 记录再分发备注。源码目录的 `tools/cast.py`、`tiles.py`、`twilight.py`、`score.py` 分别重绘角色、图块、背景和合成音频，运行前先备份默认 `assets/`。替换第三方资源时更新来源、署名和授权范围，另存授权文件，不要沿用原版备注。
