# viewer_database_view · 数据库查看

```text
src/
├── lib.rs        # 导出视图插件和挂载入口
├── browser.rs    # 从工程目录挂载三栏，按分类建立条目列表
├── selection.rs  # 切换分类、保留条目选择并更新高亮
├── pane.rs       # 创建滚动区域，恢复可见视口的位置
├── animation.rs  # 播放控制、帧选择与高亮
├── animation/
│   └── stage.rs  # 对齐并叠放预览画面中的图层
└── details.rs    # 展示条目字段、图片和分组
```
