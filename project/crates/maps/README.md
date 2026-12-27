# mota_project_maps · 区域与楼层

```text
src/
├── lib.rs               # 导出地图目录入口 maps()
├── catalog.rs           # 组织顶层区域
├── roles.rs             # 供楼层和机关共同引用的对象角色
├── main_tower.rs        # 编排主塔楼层
├── main_tower/          # 主塔
│   ├── first_floor.rs   # 一楼
│   └── second_floor.rs  # 二楼
├── underground.rs       # 编排地下楼层与密室分组
└── underground/         # 地下区域
    ├── basement.rs      # 地下一层
    ├── secret_room.rs   # 编排密室中的地图
    └── secret_room/     # 密室
        └── treasury.rs  # 宝库
```
