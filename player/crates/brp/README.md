# player_brp · 开发调试

```text
src/
├── lib.rs        # 导出 Player 的 BRP 插件
├── plugin.rs     # 按运行模式启动服务，注册查询和操作方法
├── methods.rs    # 查询当前界面，处理按下、松开和单次按键请求
├── maps.rs       # 列出地图编号和分组路径，处理勇士定位
└── animation.rs  # 读取动画序列位置和实际显示的图集帧
```
