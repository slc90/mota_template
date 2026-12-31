# mota_viewer · Viewer 程序入口

```text
viewer/
├── src/                # 程序入口
│   ├── main.rs         # 执行素材检查，或初始化日志、调试服务并打开工程
│   └── workspace.rs    # 切换地图、事件、数据库和素材浏览页
└── crates/             # Viewer 专用功能
    ├── config/         # Viewer 本机配置
    ├── window/         # 创建主窗口、文字标题栏和下方的内容区
    ├── widgets/        # 复用分组、按钮、文字和详情卡片
    ├── asset_view/     # 按类别浏览图片、试听音乐、音效和语音
    ├── database_view/  # 查看对象定义、图集切分和动画帧
    ├── map_view/       # 浏览地图，切换图层并查看方格详情
    ├── event_catalog/  # 提取可见流程和地图对象之间的关联
    └── event_view/     # 展示事件树、流程图和节点详情，试听剧情语音
```

在工作区根目录运行 `cargo run --bin Viewer`。用 `cargo run --bin Viewer -- --check-assets` 单独检查素材，与 `cargo dist` 共用素材检查和文件清单。开发构建从工作区读取 `assets/`，发布构建从 Viewer 旁读取。
