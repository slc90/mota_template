# viewer_event_view · 事件浏览

```text
src/
├── lib.rs         # 导出视图插件和挂载入口
├── browser.rs     # 装配三栏与选择状态
├── sidebar.rs     # 切换事件并独立展开分组
├── graph.rs       # 画布缩放、平移和节点选择
├── graph/         # 流程图布局和绘制
│   ├── layout.rs  # 按调度依赖排列步骤并定位条件出口
│   └── paint.rs   # 节点、连接线与后续事件入口
└── details.rs     # 展示节点说明、条件文案和关联的地图目标，试听台词配音
```
