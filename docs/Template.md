# 从《拾星塔》做一座自己的塔

这个例子把 `starter` 复制成「星灯庭」，再让守门的夜蝠学会连击，战胜它就能点亮庭灯。只改 UTF-8 JSON，不必重新编译。字段速查见 [工程与数据库](Project.md)。

## 1. 复制样板并登记新塔

在便携版目录打开 PowerShell。下面会新建 `Garden`，请先确认同名目录不存在。复制整个工程是为了让后面的数据库改动不影响原版。

```powershell
Copy-Item .\assets .\Garden -Recurse
Rename-Item .\Garden\Duskbell.mota Garden.mota
Copy-Item .\Garden\starter.json .\Garden\garden.json
Copy-Item .\Garden\floors\start.json .\Garden\floors\gate.json
Copy-Item .\Garden\floors\finish.json .\Garden\floors\roof.json
```

下面的文件名都相对 `Garden/`。**只改列出的字段，保留其余内容。**

1. 在 `garden.json` 中把 `title` 改为 `星灯庭`，`version` 改为 `garden-1`，`floors` 改为 `["gate","roof"]`。楼层按列表顺序加载，不写扩展名。
2. 在 `Garden.mota` 中把 `default` 改为 `garden`，把 `towers` 的值改成下面的对象。保留 `starter` 方便对照；两座塔各用自己的楼层，但共用工程数据库。

```json
{
  "starter": "starter.json",
  "garden": "garden.json"
}
```

把 `Garden.mota` 拖到 `Viewer.exe` 上，或在刚才的窗口运行 `.\Viewer.exe .\Garden\Garden.mota`。用 **切塔** 比较两座塔。选中一楼 D10 的魔女，检查她送的攻击石和防御石。重读前先导出想保留的草稿；详见 [查看器](Viewer.md)。

## 2. 给 F3 换一只带技能的怪物

在 `database/enemies.json` 的最外层对象中增加下面这一项。示例显示的是要合并的内容，**不要覆盖原表**。相邻条目用逗号分隔，最后一项后面不加逗号。

```json
{
  "T": ["提灯夜蝠", 5, 30, 9, 4, 5, "先攻+连击:2"]
}
```

`T` 是未占用的地图符号，`5` 复用夜蝠图像，后面依次是生命、攻击、防御、金币和技能。打开 `floors/gate.json`，把 `map` 第 3 行的 `"...##2##..."` 改成 `"...##T##..."`，只换 F3 一个格子。

用这只夜蝠比较两份礼物：初始攻击 12、防御 6 时每刀打 8，要 4 轮，先攻加双击共损 24。只拿攻击石会缩到 3 轮，损 18；只拿防御石仍打 4 轮，却只损 8。更多组合与计算见 [战斗手册](Combat.md)。

## 3. 击败夜蝠后点灯

在 `database/events.json` 的最外层对象中增加 `light_lamp`，同样保留原有条目：

```json
{
  "light_lamp": {
    "name": "第一盏灯",
    "when": "battle",
    "text": "夜蝠松开爪子，庭灯落回灯座。灯芯里藏着一枚日曜石。",
    "effect": "atk", "amount": 2, "once": true, "cue": "bell"
  }
}
```

在 `floors/gate.json` 中，紧挨着 `"map"` **之前**插入这一行：

```text
"events": {"F3":"light_lamp"},
```

按 `R` 重读，选 F3 核对怪物和事件。查看器不会执行事件。回到便携版目录，启动游戏并**重新启程**：

```powershell
.\duskbell.exe --project=.\Garden\Garden.mota --tower=garden --silent
```

从 F10 出生，找 D10 的魔女选礼物，打败 B8 的露团，取 A8 黄钥匙，再开 F5 黄门、挑战 F3。胜利后旅途记录会出现点灯文字，攻击增加 2。游戏中按 `F2` 可查看地图原稿。想完成全收集，去二楼 B5 拉杆开闸，再回一楼拿 B2 的星光。

## 楼层速查

`map` 从上往下共 11 行，每行 11 个字符，左上角 A1，右下角 K11。`name` 是层名；`zone` 从 0 起，选择章节、地砖风格和默认配乐；`bgm` 可单独换曲。`intro` 是首次抵达记录，`hint` 是提示，`after` 是本层首领战后的文字。

|符号|用途与约束|
|---|---|
|`.` `#` `@`|空地、墙、出生点。只有首层有一个 `@`。|
|`>` `<`|上楼、下楼。除顶层外每层一个 `>`，除首层外每层一个 `<`。|
|`Y B R` / `y b r`|黄蓝红门与对应钥匙。开门耗一把，门变空地。|
|`x X`|拉杆、银闸。所在楼层用同一个非空 `link`，一次打开所有同名银闸，可跨层。|
|`~` `/` `^`|同层成对的法阵、耗一把镐的裂墙、每次损失 `30 × (zone + 1)` 生命的地刺。|
|`W M P`|魔女、商猫、公主。`W` 和 `P` 共用本层 `talk`，建议分层放。`gifts` 最多两个道具符号，选一份后魔女消失。商猫可重复交易。公主负责结算。|
|`*`|收集物。全塔星号总数是目标，集齐读 `complete`，否则读 `ending`。没有星号也算集齐。|
|`p q a d s t i h $ c`|两种回复、攻防宝石、剑盾、镐、面包、钱袋、宝箱。|
|`+` `=` `!`|魔攻晶石、魔防晶石、解毒圣水。其他符号查道具表或敌人表，区分大小写。|

加层时先改 `floors`，再补齐相邻楼梯，把公主移到新终点。若把赠礼改成钥匙，记得给选另一份礼物的玩家留条路。加载器能检查尺寸、符号、楼梯和机关配对，不能替你判断每条路线的钥匙、生命是否够用。
