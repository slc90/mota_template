# mota_event · 游戏事件

```text
src/
├── lib.rs        # 公开事件接口和派生宏
├── registry.rs   # 注册事件，向游戏安装调度或读取 Bevy 的集合依赖
├── flow.rs       # 装配行为、条件分支、并行和等待，保留发言步骤的语音引用
├── runtime.rs    # 用消息上下文保存各次执行的进度，等待后续事件完成
├── snapshot.rs    # 保存和恢复未完成事件的消息与步骤进度
├── condition.rs  # 组合可求值、可查看的判定
└── model.rs      # 约束消息、行为、目标角色和后续消息
```
