# Core、规则插件和两种入口

想把地板改成「走一步就失去一点生命」，应该改哪里？如果只在键盘移动时减生命，鼠标寻路、地图预测和 Lumi 就会走出三种结果。这个样板把规则放在能被它们共同调用的位置。游戏和查看器是同一个 Rust 库的两个很薄的入口，分别见 `src/main.rs` 和 `src/bin/viewer.rs`。

## 从工程到一局游戏

`src/boot.rs` 解析启动参数，`Tower::open` 从 `.mota` 和数据库加载一座塔。`Tower` 保存本塔规则和原始楼层，`Run` 保存勇者、当前坐标、已经消耗的格子和触发过的事件。`Game` 是 Bevy Resource：把这两者、当前界面和本局的记录放在一起。

插入 `Game` 后，桌面程序安装素材和窗口，无窗口玩家只启动最小调度环境。`CorePlugin` 根据清单安装本次要用的规则，在 `Last` 阶段处理未写入的进度和退出。可选的 `BridgePlugin` 只在明确请求远程操作时安装。打开别的工程会重新建立运行环境；同一工程内换塔可以复用已经装好的插件。

| 插件 | 注册的能力 | 入口 |
|---|---|---|
| `CorePlugin` | 编排工程插件与生命周期；`Game` 统一处理命令、页面、存档和切塔 | `core.rs`、`game.rs`、`workspace.rs` |
| `CombatPlugin` / `combat` | `analyze` 预估，`resolve` 实战，`hazard` 步损 | `combat.rs` |
| `StoryPlugin` / `story` | `trigger` 公共事件、`answer` 对话选择 | `events.rs` |
| `InventoryPlugin` / `inventory` | `pickup` 拾取，`buy` 购买 | `rules.rs`、`run.rs` |
| `MusicPlugin` / `music` | 有音频设备时，`PostUpdate` 跟随页面、楼层音乐与提示音 | `sound.rs` |
| `TimelinePlugin` / `history` | 开启记录；`PreUpdate` 按播放速度推进节点 | `history.rs`、`timeline.rs` |
| `MaterialPlugin`、`DesktopPlugin` | 字体、图集、画布、键鼠与桌面显示 | `art.rs`、`desktop.rs` |
| `BridgePlugin` | 玩家观察和批量操作；开发模式另外提供取帧 | `lumi.rs` |

`.mota` 的 `plugins` 只选表中有小写 ID 的已编译实现。去掉 `music` 可做无声工程；去掉 `history` 则不再生成配套时间线。去掉战斗、剧情或道具插件后，仍依赖这些功能的格子不能正常通关，制塔时也要相应调整地图。修改清单需要重启。工程文件不加载脚本或动态库。

## 改一条规则

以追加步损为例，在库内新增模块并在 `lib.rs` 注册。把下面的插件装在 `app.add_plugins(CorePlugin)` **之后**，且只在需要的工程启用。这样先装好的标准战斗插件提供了基准值，新的实现只接手步损。

```rust
use bevy::prelude::*;
use crate::{combat, data::Tower, game::Game, run::Run};

pub struct LongNightPlugin;

fn toll(tower: &Tower, run: &Run, at: usize) -> i32 {
    combat::hazard(tower, run, at).saturating_add(1)
}

impl Plugin for LongNightPlugin {
    fn build(&self, app: &mut App) {
        let mut game = app.world_mut().resource_mut::<Game>();
        if game.tower.hooks.hazard.is_some() {
            game.tower.hooks.hazard = Some(toll);
        }
    }
}
```

地图悬停和实际移动都调用 `Tower::harm`，所以预览也会多出这一点。`toll` 内直接调用原函数 `combat::hazard`；若改调 `Tower::harm`，就会递归调用自己。这里的 `+1` 作用于所有真正走入的格子，不只是空地。若要给清单新增独立 ID，还要同时登记 `project.rs` 的白名单和 `core.rs` 的 `install_rules`，然后重新编译。碰到要改变战斗结算的规则，优先改共用的预估逻辑，确保实战与手册一致。

## 一次操作何时生效

键鼠把点击或按键转换成 `Game::act`；`Game::act_batch` 让调用者逐条检查权限，再同步执行同一套命令。这样无窗口玩家不必等每一个动画帧。一次点击寻路先检查能否到达，再按经过的格子结算步损和事件，最后处理终点。若终点拒绝接战，这一次点击整体回退；若一批动作的第三条失败，前两条仍然生效。批量操作通常在批尾写盘，遇到切档、切塔、进入回放等状态切换提前落盘。

时间线保存的是成功操作产生的状态。根节点带完整地图，子节点保存父节点号、非地图状态和本次清掉的格子，所以切分支时不需要重新执行动作。当前格式假定地图只会把格子消耗为空地。增加推箱、造墙、动态生成敌人等机制前，要把 `cleared` 扩展为带新格值的差量，并一起更新回放格式和存档校验。

数据层和运行层也有边界：图集目录有一扇新门，并不自动产生一条开门规则。改图、数值、现有技能组合或事件先看 [工程手册](Project.md)；要让一个全新符号真的挡路、消耗钥匙或改变战斗，再扩展规则和对应的查看器展示。
