# mota_image · 图片素材

```text
src/
├── lib.rs         # 导出图片目录、加载配置和图标预载入口
├── catalog.rs     # 用名称和相对路径定义图片及其分组
├── loader.rs      # 请求共享纹理，读取原图文件头和尺寸
├── scene.rs       # 将图片作为精灵加入场景
├── effects.rs     # 攻击和辅助特效的图片
├── characters.rs  # 勇士、商人、神像与人物的图片及对话立绘
├── items.rs       # 钥匙、药水、宝石、解药、主动道具、装备和宝物的图片
├── skills.rs      # 主动和被动技能的图标
├── monsters.rs    # 怪物图片
├── terrains.rs    # 地面、障碍、楼梯、门和机关的静态图片和场景图块
└── plugin.rs      # 生成图片目录，预载常用图标
```
