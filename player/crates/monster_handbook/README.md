# player_monster_handbook · 怪物手册

```text
src/
├── lib.rs         # 导出手册数据、界面与按键处理接口
├── handbook.rs    # 从当前楼层收集怪物，组织手册条目
├── input.rs       # 处理手册浏览和返回操作
├── view.rs        # 并排展示本层怪物列表和选中怪物的详情，将伪装隐藏的数值显示为 ???
└── view/          # 手册内容
    ├── list.rs    # 显示怪物图像、名称和特殊属性摘要
    └── detail.rs  # 展示选中怪物的数值、描述、特殊属性效果和战斗预估
```
