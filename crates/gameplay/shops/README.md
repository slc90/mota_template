# mota_shop_rules · 商店交易

```text
src/
├── lib.rs         # 导出交易状态、条件和商店行为
├── trade.rs       # 进入物品商店，列出可买卖的物品并结算单件交易
├── state.rs       # 记录全塔购买次数和本次进店的选择
├── conditions.rs  # 检查商店来源和玩家是否已作答
└── actions.rs     # 打开商店，按选择扣除金币、提升属性并更新价格
```
