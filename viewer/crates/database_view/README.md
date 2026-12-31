# viewer_database_view · 数据库查看

```text
src/
├── lib.rs            # 导出视图插件和挂载入口
├── browser.rs        # 从工程目录挂载三栏，按分类列出剧情人物等条目
├── selection.rs      # 切换分类、保留条目选择并更新高亮
├── pane.rs           # 创建滚动区域，恢复可见视口的位置
├── animation.rs      # 播放控制、帧选择与高亮
├── animation/        # 动画预览
│   └── stage.rs      # 按底边中点对齐图层，预览逐帧尺寸和不透明度
├── details.rs        # 展示条目字段、图片和分组
├── catalog.rs        # 将数据库分类转换为可浏览的条目和详情
└── catalog/          # 各类条目的详情生成
    ├── animation.rs  # 解析动画图层和帧信息
    ├── objects.rs    # 收集地形、怪物、角色、道具和商店的字段，展示机关两种外观、地刺伤害，列出物品商店买卖价格、怪物各阶段详情与角色逐级奖励
    └── pictures.rs   # 生成图片、图集和单帧的预览信息
```
