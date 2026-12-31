# mota_interaction · 地图交互

```text
src/
├── lib.rs         # 导出交互消息、目标、条件和完成行为
├── message.rs     # 定义事件来源接口和带来源的消息声明宏，区分剧情等可撤回交互
├── state.rs       # 跟踪一次移动涉及的交互目标和处理进度
├── mechanism.rs   # 按站位更新踏板、切换开关、判断组合条件并联动各层对象
├── conditions.rs  # 查找勇士组件，按来源、对象类型和当前楼层筛选目标
└── actions.rs     # 查询楼层对象，标记交互完成
```
