# mota_animation · 动画定义

```text
src/
├── lib.rs         # 导出动画和图层类型
├── definition.rs  # 描述图集帧序列、组合图层的偏移、尺寸、不透明度、停留时间和循环规则
├── playback.rs    # 推进播放时间，控制暂停、重播与逐帧定位
├── characters.rs  # 定义勇士四个朝向的行走帧和步行动画
├── effects.rs     # 定义闪光斩击、领域伤害和地刺突刺的动画图层
└── monsters.rs    # 定义史莱姆待机和蝙蝠攻击动画
```
