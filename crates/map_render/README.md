# mota_map_render · 地图渲染

```text
src/
├── lib.rs        # 导出地图渲染接口
├── dx12.rs       # 修正 DX12 下精灵顶点着色器重复计算批次偏移的问题
├── plugin.rs     # 为地图根实体补齐变换和可见性，安排渲染系统
├── alignment.rs  # 将精灵底部对齐到占用区域的底边中点
└── order.rs      # 区分背景与普通对象，确定精灵的前后顺序
```
