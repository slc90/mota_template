# 游戏定义与运行

```text
crates/
├── game/            # 本塔设定、素材、数据库、地图与事件编排
├── grid/            # 方格几何
├── group/           # 有序分组
├── map_system/      # 地图布局、索引与渲染
├── event_system/    # 事件定义与调度
├── gameplay/        # 玩法规则
├── game_world/      # 游戏世界、角色切换、交易、剧情和菜单操作记录与进度恢复
├── details/         # 对象详情
├── details_derive/  # 对象详情派生宏
├── config/          # 本机配置
├── window/          # 共用窗口外框，接收各程序的标题栏内容
└── runtime/         # Viewer 动态链接
```

从[本塔内容](game/README.md)进入具体定义，按[制塔任务](../guide/README.md)查找关联规则。开发运行时在工作区根目录的 `assets/` 下准备 `images/`、`music/`、`sounds/`、`voices/`，这些本地文件不随 Git 提交。
