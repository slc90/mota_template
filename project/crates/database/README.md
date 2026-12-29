# mota_project_database · 魔塔数据库

```text
src/
├── lib.rs         # 导出工程对象和数据库目录入口
├── atlases.rs     # 定义图集切分规则和布局插件
├── animations.rs  # 编排图集动画和组合动画
├── characters.rs  # 定义角色类型和外观
├── items.rs       # 定义道具类型和使用效果
├── monsters.rs    # 定义怪物类型、战斗属性和击败奖励
├── shops.rs       # 定义金币商店的价格和属性增量
├── terrains.rs    # 定义地形类型和剧情触发点
├── catalog.rs     # 安排浏览顺序，指定各分类的读取函数
└── catalog/
    ├── objects.rs    # 从对象定义读取属性、外观和奖励
    ├── pictures.rs   # 读取原图、图集和帧位置
    └── animation.rs  # 按播放顺序展开帧和图层
```
