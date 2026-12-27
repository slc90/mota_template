# mota_viewer · Viewer 程序入口

```text
viewer/
├── src/
│   ├── main.rs    # 初始化日志和调试服务，接入魔塔工程并打开主窗口
│   └── dx12.rs    # 修正 DX12 下精灵顶点着色器重复计算批次偏移的问题
└── crates/        # Viewer 专用功能
    ├── config/    # 加载并校验本机配置
    ├── window/    # 创建主窗口和标题栏下方的内容区
    └── map_view/  # 协调地图导航、地图显示和信息查看
```
