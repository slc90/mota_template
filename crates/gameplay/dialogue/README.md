# mota_dialogue · 剧情对话

```text
src/
├── lib.rs       # 导出对话队列、发言行为和结束条件
├── script.rs    # 把说话人、旁白、配音和问题组合成发言
├── journal.rs   # 保存每次对话、玩家回答、线索和结局
└── dialogue.rs  # 将发言交给当前流程，按回答判定分支，发放线索和结束本局
```

编写问题时，在[角色数据库](../../game/database/characters/src/dialogue.rs)按问题定义回答。用发言的 `ask` 指定问题，再用 `DialogueClosed` 等待玩家确认。紧接着用 `Answered` 判断本次回答。例如勇士先选择继续探索，下次再找守卫时可以选择离开。用 `HasAnswered` 查询本局是否已回答某个问题。后续事件要查询本局是否曾经接下委托时，使用 `Chose`。
