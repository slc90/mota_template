# player_status_bar · 状态栏

```text
src/
├── lib.rs             # 导出状态栏插件
├── plugin.rs          # 安排状态栏创建和数据同步
├── status.rs          # 创建状态栏，更新勇士头像与楼层名
└── status/            # 状态栏各行
    ├── attributes.rs  # 显示属性数值，标记衰弱影响
    └── ailments.rs    # 显示异常状态与层数
```
