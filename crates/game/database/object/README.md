# mota_object · 数据库对象

```text
src/
├── lib.rs         # 导出对象定义、查看图层与通行规则
├── definition.rs  # 用 DatabaseObject 关联初始定义，由 ObjectDefinition 创建场景
├── layer.rs       # 声明查看图层和放置时可附加的标记
└── passage.rs     # 规定对象占地范围内的通行和接触方式
```
