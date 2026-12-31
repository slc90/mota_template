# mota_image · 图片素材

```text
src/
├── lib.rs         # 导出素材定义、加载插件和已加载的图片资源
├── catalog.rs     # 嵌入图片文件，定义图片及其分组
├── loader.rs      # 解码图片，按相对路径保存图片句柄
├── scene.rs       # 将图片作为精灵加入场景
├── effects.rs     # 攻击和辅助特效的图片
├── characters.rs  # 勇士、商人、神像与人物的图片及对话立绘
├── items.rs       # 钥匙、药水、宝石、解药、主动道具、装备和宝物的图片
├── skills.rs      # 主动和被动技能的图标
├── monsters.rs    # 怪物图片
├── terrains.rs    # 地面、障碍、楼梯、门和机关的静态图片和场景图块
└── plugin.rs      # 按展示顺序组织各类素材，注册 ImageGroup
```
