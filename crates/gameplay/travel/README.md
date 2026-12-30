# mota_travel · 楼梯与楼层传送

```text
src/
├── lib.rs        # 导出换层请求、落脚和传送接口
├── travel.rs     # 定义换层目标、待处理请求和换层行为
├── teleport.rs   # 记录已访问楼层，生成可选目的地并处理传送器使用
├── placement.rs  # 准备换层，勇士跨层落脚后发出 MapEntered
└── arrival.rs    # 处理待执行的换层请求和抵达后的状态变化
```

切换到另一层的勇士时，`focus_map` 只切换当前楼层、访问记录和音乐。实际换层时的怪物重生与落脚规则独立处理。
