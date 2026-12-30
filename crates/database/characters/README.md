# mota_characters · 角色定义

```text
src/
├── lib.rs         # 导出勇士、朝向、步长时间与行走动画
├── party.rs       # 可选角色标记、行动方式与通行规则
├── skills.rs      # 定义主动技能、被动技能与能量规则
└── definition.rs  # 设置勇士的初始外观、属性、升级奖励与行走动画
```

勇士定义中的 `skills` 指定开局掌握的技能、初始能量、上限和每场胜利的恢复量。主动技能按排列顺序分配数字键。

在勇士定义的 `level_ups` 中从初始等级的下一级开始逐级填写。每项的 `required` 是累计经验门槛，按等级递增。生命、攻击、防御和护盾填写该级的增量。最后一项对应满级，填 `&[]` 可关闭升级。

每个角色用单独的数据库类型定义。勇士与女子分别使用各自的姓名、正面图、四向行走动画、初始属性和技能配置。

在 `party.rs` 中设置 `PARTY_MODE`。`PartyMode::Together` 让全员共用当前位置，`PartyMode::Independent { blocking: true }` 让各角色独立行动并阻挡彼此通行。将 `blocking` 设为 `false` 即可相互穿过。
