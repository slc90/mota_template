# player_brp · 开发调试

```text
src/
├── lib.rs        # 导出 Player 的 BRP 插件
├── plugin.rs     # 按运行模式启动服务，注册查询和操作方法
├── methods.rs    # 查询当前界面、对话手册阅读位置、物品焦点、装备部位和选中项，处理按下、松开和单次按键请求
├── recording.rs # 开始、查询、保存和取消路线录像
├── hero.rs       # 读取操控角色、实际位置、生命、操作状态和撤回记录
├── maps.rs       # 列出地图编号和分组路径，处理勇士定位
├── audio.rs      # 读取音频播放实体、素材路径、进度与实际音量
└── animation.rs  # 读取动画序列位置和实际显示的图集帧
```

新游戏开场期间 `player/state` 返回 `Opening`。发送 `Escape` 跳过演出，切换到 `Playing` 后再操作勇士。

对话可以发送 `KeyA`、`ControlLeft` 或 `ControlRight`，翻页可用 `PageUp` 和 `PageDown`。

## 查询勇士

调用 player/hero 查询当前操控勇士的 entity、name、map_id、path、x、y、facing、control、health 和 can_undo。未开局返回 null。配合 player/state 区分自由游玩、商店与剧情。楼传预览和跨层镜头不会改变查询到的勇士位置。

## 定位勇士

用 `player/maps` 查询地图编号。地图左下角为 (0, 0)。调用 `player/place_hero` 后，起点和落点的踏板按实际站位更新，联动机关随之改变。定位会跳过行走伤害和拾取。核对落脚效果时，先定位到相邻方格，再用 `player/press_key` 走入目标格。

## 切换角色

用 `player/press_key` 发送 `KeyU` 打开角色窗口。`player/state` 返回 `Characters` 和从零开始的选中序号。用方向键选择，按 `Enter` 确认。用 `world.query` 查询 `mota_characters::party::Joined` 可以查看已加入的勇士，`mota_characters::definition::Hero` 标记当前操控对象。

## 技能快捷键

在地图上用 `player/press_key` 发送 `{"key":"Digit1"}` 至 `{"key":"Digit9"}` 或 `{"key":"Digit0"}`。通过 `world.query` 查询 `mota_battle::skills::BattleSkills` 可核对能量、主动技能开关和被动技能。

## 录制一段路线

勇士在地图上停稳时调用 `player/recording`。用 `player/press_key` 或按下、松开按键的接口游玩。

| 参数 | 操作 |
| --- | --- |
| `{"action":"start"}` | 从当前进度开始录像 |
| `{"action":"status"}` | 查询是否正在录制和已记录的操作数 |
| `{"action":"save","name":"地下区域"}` | 保存到 Player 同级的 `replays/地下区域.mrep`，返回完整路径并结束录制 |
| `{"action":"cancel"}` | 放弃本段录像 |

剧情结局展示完毕后仍可保存本段录像。同名文件不会被覆盖，换名后可再次保存。撤回交互时同时撤回对应路线。撤回到起点之前时从新位置重新录制。读档会结束本段录制。需要调整起点时，先用 `player/place_hero` 定位，再开始录像。
