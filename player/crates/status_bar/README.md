# player_status_bar · 状态栏

```text
src/
├── lib.rs             # 导出状态栏插件
├── input.rs           # 用主键盘或小键盘数字键切换主动技能
├── plugin.rs          # 安排状态栏创建和数据同步
├── status.rs          # 共用游玩与预览的状态栏布局，按显示值更新
└── status/            # 状态栏各行
    ├── attributes.rs  # 显示属性、能量、钥匙图标和持有数量，标记衰弱影响
    ├── skills.rs      # 显示主动技能快捷键、消耗与高亮，以及被动技能格
    ├── equipment.rs   # 地图右侧按部位显示当前装备
    └── ailments.rs    # 显示异常状态与层数
```
