# 游戏定义与运行

```text
crates/
├── assets/          # 图片与音频定义、素材根目录、检查和发布清单
├── database/        # 魔塔数据库
├── grid/            # 方格几何
├── group/           # 有序分组
├── map_system/      # 地图布局、索引与渲染
├── maps/            # 区域与楼层
├── event_system/    # 事件定义与调度
├── gameplay/        # 玩法规则
├── game_flows/      # 游戏流程与剧情演出编排
├── game_world/      # 游戏世界、角色切换、交易、剧情和菜单操作记录与进度恢复
├── details/         # 对象详情
├── details_derive/  # 对象详情派生宏
├── config/          # 本机配置
├── window/          # 共用窗口外框，接收各程序的标题栏内容
└── runtime/         # Viewer 动态链接
```

目录职责见[项目架构](../docs/design/项目架构.md)。开发运行时在工作区根目录的 `assets/` 下准备 `images/`、`music/`、`sounds/`、`voices/`，这些本地文件不随 Git 提交。
