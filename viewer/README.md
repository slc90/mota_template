# mota_viewer · Viewer 程序入口

```text
viewer/
├── src/                # 程序入口
│   ├── main.rs         # 初始化日志和调试服务，接入魔塔工程并打开主窗口
│   └── workspace.rs    # 切换地图、事件、数据库和按类别浏览原图、试听音乐和音效页
└── crates/             # Viewer 专用功能
    ├── config/         # Viewer 本机配置
    ├── window/         # 创建主窗口和标题栏下方的内容区
    ├── widgets/        # 复用分组、按钮、文字和详情卡片
    ├── asset_view/     # 按类别浏览原图、试听音乐和音效
    ├── database_view/  # 查看对象定义、图集切分和动画帧
    ├── map_view/       # 浏览地图，切换图层并查看方格详情
    ├── event_catalog/  # 提取可见流程和地图对象之间的关联
    └── event_view/     # 展示事件树、流程图和节点详情
```

在工作区根目录运行 `cargo run --bin Viewer`。
