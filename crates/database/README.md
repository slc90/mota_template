# 魔塔数据库

`object` 定义对象与初始数据的关联、查看图层和通行规则。`attributes` 提供可组合的属性。`atlases`、`animations` 和 `appearance` 分别定义图集、动画和对象外观。

按游戏概念在 `characters`、`monsters`、`items`、`shops`、`terrains` 中声明具体类型。由 `catalog` 组织各类定义和条目顺序，详情展示由 `viewer_database_view` 负责。
