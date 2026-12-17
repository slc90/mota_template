# 工程与文件型数据库 · 格式 1

**先复制样板，再改自己的塔。** 默认入口是 [`assets/Duskbell.mota`](../assets/Duskbell.mota)，它和各张表都是 UTF-8 JSON，不需要数据库服务。工程根目录是包含 `assets/` 的可写目录。工程内部的文件路径从 `assets/` 算起，子目录用 `/`，不可用绝对路径、反斜杠或 `..`。

## 新增一座塔

1. 复制 `assets/starter.json` 为 `assets/garden.json`，修改 `title` 和存档 `version`（例如 `garden-1`）。各塔是独立配置，不再从 `tower.json` 继承字段。
2. 将 `assets/floors/start.json`、`finish.json` 复制为 `garden_1.json`、`garden_2.json`，在新塔中设置 `"floors":["garden_1","garden_2"]`。列表顺序就是爬塔顺序。若直接沿用同一楼层 ID，修改该文件会影响所有引用它的塔。
3. 在 `.mota` 的 `towers` 对象里加 `"garden":"garden.json"`，选择塔 ID `garden`，或把 `default` 改成 `garden`。要创建独立工程入口，可以另存为 `assets/Garden.mota`，将不需要的塔从新清单删掉。**复制入口不会复制数据库**；要独立改数值，复制 `database/` 并改新入口中的表路径。
4. 在查看器里核对出生点、楼梯、地图符号与事件，再从头试玩。地图规则见 [Template.md](Template.md)。切换塔只加载所选的塔文件和楼层；共享表中的错误则会影响整个工程。

### 入口字段

|键|类型与约定|
|---|---|
|`format`|整数 `1`，指工程结构版本。|
|`title`、`version`|非空字符串，工程标题与发布版本；都不是存档兼容标识。|
|`towers`、`default`|塔 ID → JSON 文件，默认塔须出现在清单中。内置 `tower`、`starter`、`trials`。|
|`plugins`|内置插件 ID 数组，默认 `combat`、`story`、`inventory`、`music`、`history`。未知或重复 ID 报错，不从磁盘执行脚本。基础运行时、数据库和渲染不在此列表中。|
|`database`|下表八个键分别对应一个 JSON 路径。所有塔共用这组表。|

塔、楼层、素材和表记录的普通 ID 只用英文字母、数字、`_` 和 `-`，区分大小写。为兼容 Windows，楼层不能仅大小写不同。记录以对象的键作为稳定 ID，不用数组顺序命名；重复键报错。**显示名可改，已使用的 ID 不要随意重排或复用。**

### 塔文件与存档

`title`、`subtitle`、`finale`、`ending`、`complete` 控制标题与结局文案，详见 [starter.json](../assets/starter.json)。`chapters` 和 `themes` 长度一致，各 1–3 项；`zone` 为从零起的章节号，章节配乐引用音乐 ID。`shop_id` 缺省为 `standard`。

`start` 必填 `hp`（正整数）、`atk`、`def`、`gold`、`keys`（黄、蓝、红三项）；可选 `pick`、`bread`、`bell`、`sword`、`shield`、`mdef`、`matk`、`poison`、`weak`、`curse`，缺省为 0。数值为非负 32 位有符号整数。装备计数不会在载入时再次叠加属性，初始攻防应填实际总值。

塔文件的 `version` 是存档兼容标识。重新排列楼层、更改符号含义或调整进度规则时，给这座塔换一个新版本。原塔仍为 `dusk-2` 和 `starter-1`，新增属性对旧档补零。迁移旧工程时，把内嵌的 `items`、`enemies` 拆成各自的文件，把原 `shop` 数组放进 `shops.json` 的 `standard` 键下，删除原来的三个字段，并补全以前靠继承取得的塔字段。

## 八张表

示例在 [database/](../assets/database/)。每张表都是一个 JSON 对象。怪物、道具两个表用**单字符地图符号**作 ID，不能互相重叠，不能用空白、控制字符或场景保留符号 `.#/@<>WPYBRMXx^~`。

|表|一条记录的格式与含义|
|---|---|
|`enemies`|`"z":["黑骑士",29,120,39,21,12,"防反+首领"]`：名称、角色列、生命、攻击、防御、金币、技能。生命为正，其他数值非负，技能用 `+` 组合，详见 [Combat.md](Combat.md)。|
|`items`|`"+":["魔攻晶石",32,"matk",3]`：名称、图块列、效果、数量。`*` 的显示名按本塔 `finale.relic` 覆盖，不写回共享表。|
|`shops`|商店 ID → 1–5 个商品的有序数组。每项在道具四元组后加非负基础价格，例如 `["黄钥匙",14,"yellow",1,9]`。顺序即货架位置。|
|`actors`|角色资料 `{name,symbol,index,desc}`；`@ W P M` 依次用角色图集 0–3 列。|
|`equipment`|装备资料 `{name,item,desc}`。`item` 引用道具符号，效果须与装备 ID `sword` 或 `shield` 相同。加成数值只在道具表配置。|
|`statuses`|`poison`、`weak`、`curse` 的 `{name,desc}`。状态机制由战斗模块实现，改描述不会更改公式。|
|`events`|公共事件 ID → 事件对象，楼层只引用 ID。|
|`assets`|素材 ID → `{name,kind,index,path,source,license}`，见下文。|

道具、商品和事件奖励共用效果表：`hp atk def matk mdef gold yellow blue red pick bread sword shield bell cure`。数量为正整数；`cure` 一次清除三种异常，约定写 `1`。例如 `=` 给 6 点魔防，`!` 净化。新增图块不会自动产生新效果或地图符号。

## 楼层事件和配乐

在楼层对象中可加入这两个字段。以下为片段示例，要求 E5 放敌人、F6 放道具，D4 建议留为可走的地面。

```json
{
  "bgm": "tide",
  "events": {"enter":"dawn", "D4":"mist", "E5":"oath", "F6":"letter"}
}
```

`bgm` 省略或为空字符串时沿用章节 `themes[zone]`。`events` 省略即不挂接公共事件。`enter` 对应到达楼层的 `arrive`，其他键用大写列 A–K 加行号 1–11（左上角 A1），分别对应踩格 `step`、战斗 `battle`、拾取 `pickup`。每个位置一个事件；同一公共事件可在多层引用。

```json
{
  "mist": {
    "name":"雾中泉", "when":"step", "text":"一掬甘泉，伤口渐渐愈合。",
    "effect":"hp", "amount":50, "cue":"pick", "once":true
  }
}
```

`name`、`when`、`text` 必填。默认只触发一次；明确设 `once:false` 才允许重复触发，注意可反复领取奖励的风险。无奖励时同时省略 `effect` 和 `amount`，无音效时省略 `cue`。`cue` 只能指向 `se` 音效，不能填音乐或文件路径。

## 素材索引与再分发

- `cast_00`–`cast_29` 是 `cast.png` 的 30 列；`tile_00`–`tile_63` 是 `tiles.png` 的 64 列。`index` 从 0 起，动画帧与章节变体不另占 ID。`twilight` 是 `background` 类型的 `twilight.png`。
- `bgm` 为 `tea dusk tide crown`；`se` 为 `bell deny door hit key pick shop stairs step talk undo win`。音频和背景的 `index` 为 0。音频 ID 与 `audio/<ID>.wav` 文件名一致。加入新曲时同时放入 WAV、登记素材、再引用 ID。
- 模板附带素材标注了原创生成脚本 `source` 与再分发备注 `license`。替换美术时保持列和布局一致；替换或引入第三方资源时，逐项更新来源、署名要求和授权范围，保留授权文件，不能沿用模板的原创说明。

程序入口 `Tower::open(path, campaign)` 接受工程文件路径，空塔 ID 取 `default`；`Tower::load(campaign)` 使用默认工程。修改配置后需要重新加载，程序不会自动回写源文件。配置校验能发现缺失引用、类型错误、无效符号及楼梯配对等问题，不能证明路线可达或资源足够通关。
