# mota_project · 魔塔工程

```text
project/
├── src/
│   └── lib.rs     # 导出素材目录、插件、地图目录、事件定义和游戏安装入口
├── assets/
│   ├── images/    # 原始图片
│   ├── music/     # 音乐文件
│   └── sounds/    # 音效文件
└── crates/        # 这座塔的内容
    ├── events/    # 编排游戏行为、机关和剧情的调度
    ├── images/    # 嵌入原图并注册图片树
    ├── music/     # 定义音乐和分组
    ├── sounds/    # 定义音效和分组
    ├── database/  # 定义图集切分，组合外观、游戏属性和图层，定义可复用对象
    └── maps/      # 编排各区域的地图目录和楼层布局
```

## 制作和检查事件

在 `crates/maps/src/roles.rs` 定义角色组件，把它放到对应楼层的对象上。在 `crates/events/src/messages.rs` 定义消息，在 `crates/events/src/catalog.rs` 用 `EventRegistry::define` 集中编排每种消息的流程。判定放在 `checks.rs`，行为放在 `actions.rs` 或其子模块。

Viewer 在原图加载和图集布局准备完成后用 `MapIndex::build` 索引整座塔，再用 `events()?.inspect(world)` 读取调度。查看「红龙封印解除」可以核对一楼的来源、二楼的目标、并行和等待。从一楼中央的黄门可以打开未分组的「守卫的警告」。

## 接入游戏

1. 在构建 Bevy App 时调用 `mota_project::install_events`。安装 `mota_image::ImagePlugin`、`mota_project::ProjectImagePlugin` 和 `mota_project::ProjectAtlasPlugin`，在启动阶段完成后用 `mota_project::maps()` 构建 `MapIndex` 并插入 World，打开地图时按同一目录顺序调用 `mota_map_index::spawn_map`。
2. 从场景对象读取 `InstanceHandle`。交互系统发送 `game::Interact(handle)`，战斗系统确认击败后发送 `game::MonsterDefeated(handle)`。战斗奖励和拾取属性从场景读取，保留来源对象直到结算完成。
3. 一局游戏使用一份 `game::Adventure`。对话界面读取 `dialogue` 队首，在玩家关闭对话时移除该条。队列清空后等待对话的步骤继续。
4. 地图切换系统取走 `destination`，按句柄打开目标地图并定位勇士。事件系统在 `PostUpdate` 根据 `removed` 同步已打开的门、已拾取的物品和已移除的怪物。实例句柄只在同一版本的地图布局中有效。
