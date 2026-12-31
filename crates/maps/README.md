# mota_maps · 区域与楼层

```text
src/
├── lib.rs               # 导出地图目录、起始地图、机关角色和楼传定义
├── catalog.rs           # 组织顶层区域，指定起始地图
├── roles.rs             # 定义机关联动和楼梯连接使用的对象标记
├── main_tower.rs        # 编排主塔楼层
├── main_tower/          # 主塔
│   ├── first_floor.rs   # 一楼，勇士和女子的初始位置、铁剑、铁盾、霜刃、绿头怪的不同掉落与五阶段封印红龙的分段血条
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

在怪物的放置标记中写 `drops(YellowKey)` 即可指定掉落黄钥匙。未加标记的怪物没有掉落。一楼的绿头怪在 (3, 4) 掉落黄钥匙，在 (3, 7) 掉落红药水。封印红龙最后一个阶段被击败后，在 (7, 10) 留下蓝宝石。

开局在一名角色上放置 `Hero` 指定操控对象。其他开局可选角色放置 `Joined`。所有角色都需要指定 `Facing`。

在楼梯上用 `StairLanding::FromBelow` 标记从下层上来时的落点，用 `StairLanding::FromAbove` 标记从上层下来时的落点。上下楼器按同一座塔内相邻的层序查找落点。在楼层根实体添加 `NoFloorTools` 可禁用两种道具，例如别馆的庭院和藏书室。
