# player_dialogue · 剧情对话界面

```text
src/
├── lib.rs       # 导出对话插件和输入注册入口
├── plugin.rs    # 安排对话界面的更新
├── dialogue.rs  # 显示发言人、单侧立绘、台词和回答选项，预取下一句的立绘
└── input.rs     # 处理选择、推进、自动阅读和跳过，按发言位置控制语音
```
