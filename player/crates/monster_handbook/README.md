# player_monster_handbook · 怪物手册

```text
src/
├── lib.rs         # 导出手册数据、界面与按键处理接口
├── handbook.rs    # 从当前楼层收集怪物，组织手册条目
├── input.rs       # 处理手册浏览和返回操作
├── view.rs        # 管理手册面板和共用文字样式
└── view/          # 手册内容
    ├── list.rs    # 绘制怪物列表，按危险程度标记预计伤害
    └── detail.rs  # 展示选中怪物的属性、说明和战斗预估
```
