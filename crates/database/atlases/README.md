# mota_atlas · 规则图集

```text
src/
├── lib.rs          # 导出图集类型和加载插件
├── atlas.rs        # 切分定义、帧引用与像素范围
├── scene.rs        # 从帧引用创建 BSN 外观
├── loader.rs       # 从文件头读取尺寸，校验网格范围并复用布局
└── definitions.rs  # 定义角色、怪物、攻击和辅助特效图片的切分规则
```
