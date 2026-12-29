# 游戏定义与运行

目录职责见[项目架构](../docs/design/项目架构.md)。编译前在工作区根目录的 `assets/` 下准备 `images/`、`music/`、`sounds/`，这些本地文件不随 Git 提交。

添加怪物时，在 `database/monsters/src/` 中声明组件类型并实现 `DatabaseObject`，在 `database/catalog/src/catalog.rs` 登记类型。在地图的 `map!` 中写 `GreenSlime at (3, 5);` 指定位置。需要参与机关联动时，可以像 `Dragon at (6, 10) { SealGuardian EventLayer };` 一样附加角色和图层标记。

在 `maps/src/roles.rs` 定义机关角色，在 `gameplay/` 中按玩法定义条件与行为，在 `game_flows/src/catalog.rs` 编排流程。通过 Viewer 的地图、数据库和事件查看页核对对象与联动关系。
