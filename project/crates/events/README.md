# mota_project_events · 本塔事件

```text
src/
├── lib.rs        # 导出事件定义与安装入口
├── catalog.rs    # 组装常规交互、封印机关和剧情
├── messages.rs   # 消息来源与可见事件名称
├── checks.rs     # 读取来源标记、背包、生命和对话状态
├── actions.rs    # 发出后续消息、对话与授剑
├── actions/
│   ├── doors.rs     # 钥匙与机关共用的开门逻辑
│   └── ordinary.rs  # 战斗结算、拾取、开锁与楼层移动
├── ailments.rs   # 勇士的异常状态和层数变更
├── shop.rs       # 全塔购买次数、商店选择与结算
└── state.rs      # 勇士背包与操作状态、菜单许可、对话队列和传送请求
```
