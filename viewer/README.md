# mota_viewer · Viewer 程序入口

```text
viewer/
├── src/
│   ├── main.rs    # 初始化日志和调试服务，接入魔塔工程并打开主窗口
│   ├── workspace.rs # 切换地图、事件、数据库和素材查看页
│   └── dx12.rs    # 修正 DX12 下精灵顶点着色器重复计算批次偏移的问题
└── crates/        # Viewer 专用功能
    ├── config/    # 加载并校验本机配置
    ├── window/    # 创建主窗口和标题栏下方的内容区
    ├── widgets/   # 分组、按钮、文字和详情卡片
    ├── asset_view/ # 按类别浏览原始素材
    ├── database_view/ # 查看对象定义、图集切分和动画帧
    ├── map_view/  # 协调地图导航、地图显示和信息查看
    ├── event_catalog/ # 从工程定义提取可见流程和地图对象关联
    └── event_view/    # 展示事件树、流程图和节点详情
```
