# mota_monsters · 怪物定义

```text
src/
├── lib.rs         # 导出怪物类型与共用组件
├── definition.rs  # 组合属性、奖励和外观，校验占地范围与战斗触发格
├── roster.rs      # 按族汇总类型声明产生的数据库条目
├── special.rs     # 声明 SpecialAttribute 并导出各属性类型
├── special/       # 每种属性一个文件，另有战斗、落脚和战后共用的数据
├── bats.rs        # 定义蝙蝠
├── dragons.rs     # 标记首领，为红龙和封印红龙的各阶段设置魔龙属性
└── slimes.rs      # 定义绿头怪及其特殊属性组合
```

在各族的 `monsters!` 中按显示顺序声明怪物。新增一族时，在 lib.rs 导出该模块的类型，在 roster.rs 接入该族的 definitions()。

## 多阶段怪物

在 `MonsterDefinition.first` 设置第一阶段，按挑战顺序把后续阶段写入 `following`。普通怪物的 `following` 为空。每个阶段分别指定属性、图片和待机动画。占地、战斗触发格和奖励由整只怪物共用。放置时用 `PhaseBar(7, 13)` 指定血条中心所在的地图格。

## 组合属性

在 `MonsterInfo.specials` 中引用属性。以[幻影绿头怪](src/slimes.rs)为例，伪装隐藏手册中的攻击和金币，以及手册和地图中的攻击临界。先攻让怪物在勇士出手前攻击一回合，魔攻与连击使这一回合中的两次攻击都无视防御。

```rust
MonsterInfo {
    description: None,
    specials: &[
        &Disguise(&[Stat::Attack, Stat::Gold, Stat::Critical]),
        &FirstStrike,
        &Magic,
        &Combo(2),
    ],
}
```

变身目标直接引用怪物类型，例如 `TransformInto(&Bat)`。同一只怪物同时具有重生和变身时，重生优先。

## 修改或新增属性

每个属性在 [special/](src/special) 下有一个文件，类型字段保存参数，`name` 和 `effect` 提供手册与 Viewer 的文案。修改[破甲](src/special/armor_break.rs)的比例时，只需修改文件中的 `PERCENT`，伤害计算和说明都会使用新值。

新增属性时，在独立文件中实现 [SpecialAttribute](src/special.rs)，在 `special.rs` 中声明模块并导出类型，再将属性加入怪物定义。根据触发时机实现所需的方法。

| 触发时机 | 方法 | 示例 |
| --- | --- | --- |
| 计算战斗参数 | `combat` | [连击](src/special/combo.rs) |
| 攻击穿过护盾 | `recovery` | [吸血](src/special/drain.rs) |
| 发放奖励后 | `victory` | [退化](src/special/degenerate.rs) |
| 怪物被击败 | `defeated` | [变身](src/special/transform.rs) |
| 勇士走完一步 | `on_step` 和 `StepEffect` | [夹击](src/special/pincer.rs) |
| 显示地图或手册 | `visible`、`masks` | [潜伏](src/special/hidden.rs)、[伪装](src/special/disguise.rs) |

同一种属性可以参与多个阶段。例如[仇恨](src/special/hatred.rs)在 `combat` 中追加绕过护盾的伤害，在 `victory` 中减半已有仇恨。战斗预估只读取战斗参数，结算胜利时才改变勇士的状态。

[战斗规则](../../../gameplay/battle/README.md)统一处理攻击顺序、护盾抵扣和状态写回。新增属性需要新的结算时机或新的持久状态时，再扩展相应的玩法规则和存档。

## 地图示例

[二楼](../../maps/src/main_tower/second_floor.rs) 放置了潜伏、阻击、夹击、变身和重生等怪物，还有探知器与圣十字架。[地下一层](../../maps/src/underground/basement.rs) 放置了坚固、模仿、吸血、仇恨和自爆等怪物。
