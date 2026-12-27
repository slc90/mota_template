# mota_map · 地图定义

```text
src/
├── lib.rs        # 导出地图目录和地图组件
├── catalog.rs    # 用 MapGroup 组织可重复打开的 MapDefinition
├── layout.rs     # 展开 map! 中的铺满、边框、单点和范围放置
├── placement.rs  # 按对象类型生成场景，约束可追加的实例标记
└── map_types.rs  # 定义地图尺寸、方格坐标、对象占用范围和查看图层
```
