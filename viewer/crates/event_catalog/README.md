# viewer_event_catalog · 只读事件目录

```text
src/
├── lib.rs      # 公开目录与双向定位请求
├── catalog.rs  # 可见事件、台词语音引用、分组和对象反查
├── links.rs    # 沿消息来源追踪后续可见事件
└── origin.rs   # 从发出消息的行为提取入口条件和来源
```
