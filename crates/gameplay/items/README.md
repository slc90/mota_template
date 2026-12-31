# mota_pickup · 道具拾取与使用

```text
src/
├── lib.rs      # 导出拾取行为 Collect 和主动道具操作 ToolUse
├── tool.rs     # 选中时确定作用目标和不可用原因，确认时执行效果并扣除一份
└── collect.rs  # 按道具效果更新背包或属性，移除已拾取的道具
```
