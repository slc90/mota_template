# viewer_event_view · 事件浏览

```text
src/
├── lib.rs       # 导出视图插件和挂载入口
├── browser.rs   # 装配三栏与选择状态
├── sidebar.rs   # 切换事件并独立展开分组
├── graph.rs     # 画布缩放、平移和节点选择
├── graph/
│   ├── layout.rs # 按调度依赖排列步骤并定位条件出口
│   └── paint.rs  # 节点、连接线与后续事件入口
├── details.rs   # 显示条件参数和地图目标
└── ui.rs        # 视图内共享的文字与按钮
```
