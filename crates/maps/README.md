# mota_maps · 区域与楼层

```text
src/
├── lib.rs               # 导出地图目录、起始地图、机关角色和楼传定义
├── catalog.rs           # 组织顶层区域，指定起始地图
├── roles.rs             # 定义机关联动和楼梯连接使用的对象标记
├── main_tower.rs        # 编排主塔楼层
├── main_tower/          # 主塔
│   ├── first_floor.rs   # 一楼，五阶段封印红龙与分段血条
│   └── second_floor.rs  # 二楼，毒沼绿头怪附近有解毒药和解衰药水
├── underground.rs       # 编排地下楼层与密室分组
├── underground/         # 地下区域
│   ├── basement.rs      # 地下一层，咒术绿头怪附近有解慢药水和解咒药水
│   ├── secret_room.rs   # 编排密室中的地图
│   └── secret_room/     # 密室
│       └── treasury.rs  # 宝库
├── teleport.rs          # 定义楼层传送的分区、层序与落脚点
├── annex.rs             # 编排别馆地图
└── annex/               # 别馆
    ├── courtyard.rs     # 庭院
    └── library.rs       # 藏书室
```
