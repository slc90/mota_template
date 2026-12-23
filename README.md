# 魔塔 Viewer

Viewer 用于只读查看随程序编译的魔塔工程。计划中的查看功能见[需求文档](docs/features/README.md)。

## 工程结构

| 目录 | 职责 |
| --- | --- |
| `crates/project` | 为魔塔工程数据定义预留 |
| `crates/runtime` | Bevy 与 bevy_widgetry 动态链接入口 |
| `viewer/src` | 启动、日志、主窗口和插件装配 |
| `viewer/crates/map_view` | 为地图查看功能预留 |

Viewer 专用功能放在 `viewer/crates/` 下，按功能引入。魔塔工程定义保持独立，不依赖 Viewer。
