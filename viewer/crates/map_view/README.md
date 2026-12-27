# viewer_map_view · 地图浏览

```text
src/
├── lib.rs            # 导出 MapViewPlugin 和 mount
├── navigation.rs     # 构建地图树，处理地图选择和事件目标定位
├── navigation/       # 地图树的展示
│   └── tree.rs       # 绘制分组和地图行，按内容调整树的尺寸
├── display.rs        # 中间地图显示，组合画布、选框和工具栏
├── display/          # 视角与方格交互
│   ├── camera.rs     # 管理相机和画布纹理，处理平移、缩放与坐标换算
│   ├── controls.rs   # 处理工具栏操作，更新缩放百分比
│   ├── layers.rs     # 切换查看图层，淡化其他对象并标记事件范围
│   ├── outline.rs    # 将选中方格和事件范围投影为画布上的边框
│   └── selection.rs  # 将点击位置换算为方格坐标并切换选中状态
├── inspection.rs     # 右侧信息查看，按选择显示地图信息或方格详情
├── inspection/       # 对象详情
│   ├── objects.rs    # 按图层收集方格内的对象，读取属性和关联事件
│   └── rows.rs       # 展示可折叠的对象条目和进入事件流程的按钮
├── view.rs           # 装配三个区域，安排地图切换并挂载整体布局
├── view/             # 区域布局
│   └── resize.rs     # 拖动分隔条时在画布和右栏之间分配宽度
├── state.rs          # 共享目录节点、地图选择、已打开的地图和选中方格
├── scene.rs          # 加载并校验新地图，成功后替换旧场景
├── icons.rs          # 嵌入图标并创建图标控件
└── icons/            # 地图树和工具栏使用的 SVG 图标
    ├── folder.svg    # 地图分组
    ├── map.svg       # 单张地图
    ├── zoom_out.svg  # 缩小地图
    ├── zoom_in.svg   # 放大地图
    └── center.svg    # 地图居中并恢复原比例
```
