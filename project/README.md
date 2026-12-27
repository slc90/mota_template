# mota_project · 魔塔工程

```text
project/
├── src/
│   └── lib.rs     # 向程序入口导出 ProjectImagePlugin 和 maps()
├── assets/
│   └── images/    # 按角色、道具、怪物和地形存放图片文件
└── crates/        # 这座塔的内容
    ├── events/    # 编排游戏行为、机关和剧情的调度
    ├── images/    # 嵌入图片，定义图集并注册素材树
    ├── database/  # 组合外观、游戏属性和图层，定义可复用对象
    └── maps/      # 编排各区域的地图目录和楼层布局
```
