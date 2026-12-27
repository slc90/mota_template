# 工程导航

- [项目架构](docs/design/项目架构.md)
- [魔塔工程与 Viewer 需求](docs/features/README.md)

## 工程规则

执行任务时遵守 [rules/](rules/) 中适用的规则。

- 本项目仅供作者个人使用，因此不编写测试代码。按需使用构建、格式检查和 Clippy 验证修改。
- 除非用户明确要求，否则不为旧版接口、配置或数据格式保留兼容逻辑。
- [常用命令](rules/common-commands.md)
- [crate 划分原则](rules/crate-boundaries.md)
- [日志规则](rules/logging.md)
- 提交前阅读并遵守 [Git 提交规则](rules/git.md)。

## 类型驱动开发（Type-Driven Development）

- 优先让 Rust 类型表达游戏概念及其关联。能在编译期确定的关系，直接引用类型并用 Trait 约束，避免依赖手写字符串、数字编号或类型名称查找。
- 用 Bevy 组件表达地图对象在规则中的角色。例如给封印门附加 `DragonSealDoor`，开门规则按这个组件类型选择目标。需要联动多扇门时，可以让它们共享标记。
- 用字段保存参数和运行时状态。仅阈值不同的条件复用同一类型，例如 `HealthAbove(100)` 和 `HealthAbove(200)`。
- 魔塔内容以 Rust 代码为准。Player 执行规则，Viewer 只读展示同一份定义，方便作者检查制作结果。需要补充展示信息时，优先从类型和参数派生，避免另写一份事件关系。
