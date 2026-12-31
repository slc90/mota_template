# player_window · 游戏窗口与画布

在 [title.txt](../../../crates/game/settings/title.txt) 设置窗口名称，在 `title_bar.rs` 中用 `content()` 编排窗口按钮左侧的内容。样板用 `TitleImage(YELLOW_KEY)` 引用黄钥匙原图，用 `WidgetryWindowTitle` 显示窗口名称。只显示图案时可以移除文字节点。装饰节点保留 `Pickable::IGNORE`，方便拖动窗口。

```text
src/
├── lib.rs        # 导出窗口尺寸、游戏画布和安装入口
├── prompt.rs     # 游戏内提示框
├── title_bar.rs  # 定义标题栏布局和样式，复用工程图片
└── window.rs     # 引用本塔名称，按画面缩放比例调整窗口、5∶3 画布和居中的正方形地图视口
```
