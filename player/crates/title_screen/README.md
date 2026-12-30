# player_title_screen · 标题界面

```text
src/
├── lib.rs         # 导出标题界面插件与按键注册入口
├── plugin.rs      # 管理标题画面的创建与移除
├── background.rs  # 绘制标题背景
├── menu.rs        # 创建标题菜单，高亮选中项并派发菜单操作
└── input.rs       # 处理标题菜单的方向键和确认操作
```
