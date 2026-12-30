# mota_game_world · 游戏世界

```text
src/
├── lib.rs       # 导出一局游戏的创建、清理和快照接口
├── snapshot.rs  # 从常驻实体采集进度，按工程布局恢复一局游戏
├── storage.rs   # 按档位读写存档文件，查找最近保存的记录
└── session.rs  # 创建各层实体，定位唯一勇士，初始化本局状态并在结束时清理
```
