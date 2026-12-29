# mota_project_images · 工程图片素材

```text
src/
├── lib.rs         # 公开素材分类和 ProjectImagePlugin
├── effects.rs     # 攻击和辅助特效的原图
├── embed.rs       # 以 project/assets/images 为根目录嵌入图片
├── characters.rs  # 勇士、神像与人物的原图
├── items.rs       # 钥匙、药水和宝石的静态图片
├── monsters.rs    # 怪物的完整原图
├── terrains.rs    # 地面、墙壁、楼梯和门的静态图片
└── plugin.rs      # 按展示顺序组织各类素材，注册 ImageGroup
```

金币商店使用样板的神像图集。将 `魔塔样板19301/Graphics/Characters/002-npc02.png` 原样放入 `project/assets/images/characters/`。
