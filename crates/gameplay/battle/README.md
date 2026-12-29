# mota_battle · 普通战斗

```text
src/
├── lib.rs         # 导出战斗预估、结算、条件和奖励行为
├── ordinary.rs    # 根据双方属性计算生命损失、攻击临界和战斗结果
├── conditions.rs  # 检查勇士生命是否高于阈值、来源怪物是否仍在本层
└── actions.rs     # 结算战斗、发放奖励并移除被击败的怪物
```
