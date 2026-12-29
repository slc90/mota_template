# mota_travel · 楼梯与楼层传送

```text
src/
├── lib.rs        # 导出换层请求、落脚和传送接口
├── travel.rs     # 定义换层目标、待处理请求和换层行为
├── teleport.rs   # 记录已访问楼层，生成可选目的地并处理传送器使用
├── placement.rs  # 通知观察者准备换层，将勇士放到目标方格
└── arrival.rs    # 处理待执行的换层请求和抵达后的状态变化
```
