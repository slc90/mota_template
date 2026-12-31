# mota_dialogue · 剧情对话

```text
src/
├── lib.rs       # 导出对话队列、发言行为和结束条件
├── script.rs    # 配置说话人的姓名、位置、立绘和问题选项
├── journal.rs   # 保存每次对话、玩家回答、线索和结局
└── dialogue.rs  # 将发言交给当前流程，按回答判定分支，发放线索和结束本局
```
