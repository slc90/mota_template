# mota_image · 图片素材

```text
src/
├── lib.rs         # 导出素材定义、加载插件和已加载的图片资源
├── catalog.rs     # 嵌入图片文件，定义原图与图片分组
├── loader.rs      # 解码图片，按相对路径保存原图句柄
├── scene.rs       # 将图片作为精灵加入场景
├── effects.rs     # 攻击和辅助特效的原图
├── characters.rs  # 勇士、神像与人物的原图
├── items.rs       # 钥匙、药水、宝石、解药和宝物的图片
├── monsters.rs    # 怪物的完整原图
├── terrains.rs    # 地面、墙壁、楼梯、门的静态图片和场景图块原图
└── plugin.rs      # 按展示顺序组织各类素材，注册 ImageGroup
```

金币商店使用样板的神像图集。将 `魔塔样板19301/Graphics/Characters/002-npc02.png` 原样放入 `assets/images/characters/`。

解药图标取自 `魔塔样板19301/Graphics/Icons/`，原样复制到 `assets/images/items/` 并按下表命名。

| 解药 | 原图 | 文件名 |
| --- | --- | --- |
| 解毒药 | 103-09.png | antidote.png |
| 强身药 | 103-10.png | tonic.png |
| 迅捷药 | 103-11.png | haste_potion.png |
| 圣水 | 103-16.png | holy_water.png |
