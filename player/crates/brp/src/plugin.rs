use crate::animation::{Frame, animations};
use crate::maps::{Floor, Landing, maps, place_hero};
use crate::methods::{PressKey, State, key_down, key_up, press_key, state};
use bevy::prelude::*;
use bevy_brp_extras::{AgentTool, AppAgentToolExt};
use bevy_brp_runtime::BrpRuntimePlugin;
use bevy_remote::{RemoteMethodSystemId, RemoteMethods};

const AUDIO: &str = "player/audio";
const ANIMATIONS: &str = "player/animations";
const RECORDING: &str = "player/recording";
const HERO: &str = "player/hero";
const MAPS: &str = "player/maps";
const PLACE_HERO: &str = "player/place_hero";
const STATE: &str = "player/state";
const KEY_DOWN: &str = "player/key_down";
const KEY_UP: &str = "player/key_up";
const PRESS_KEY: &str = "player/press_key";

/// 按运行模式启动 BRP，并发布 Player 操作和状态查询。
pub struct PlayerBrpPlugin {
    /// 主世界监听端口。
    pub port: u16,
    /// 渲染世界监听端口。
    pub render_port: u16,
}

impl Plugin for PlayerBrpPlugin {
    fn build(&self, app: &mut App) {
        // 允许通过 world.query 核对实际创建的楼层及其实体身份。
        app.register_type::<mota_grid::MapSize>()
            .register_type::<mota_grid::GridPosition>()
            .register_type::<mota_map_render::MapSprite>()
            .register_type::<mota_map_index::MapId>()
            .register_type::<mota_map_index::CurrentMap>()
            .register_type::<mota_map_index::InstanceHandle>();
        if app
            .world()
            .contains_resource::<player_lifecycle::Headless>()
        {
            // 无窗口主循环自行推进，不依赖 Winit 的唤醒代理。
            app.add_plugins(bevy_brp_extras::BrpExtrasPlugin::with_port(self.port));
        } else {
            app.add_plugins(BrpRuntimePlugin::with_ports(self.port, self.render_port));
            let audio = app.world_mut().register_system(crate::audio::playing);
            app.world_mut()
                .resource_mut::<RemoteMethods>()
                .insert(AUDIO, RemoteMethodSystemId::Instant(audio));
            app.register_agent_tool(
                AgentTool::new(
                    "player_audio",
                    AUDIO,
                    "读取实际播放中的音频文件、进度和音量",
                )
                .result_schema_for::<Vec<crate::audio::Playing>>(),
            );
            let frames = app.world_mut().register_system(animations);
            app.world_mut()
                .resource_mut::<RemoteMethods>()
                .insert(ANIMATIONS, RemoteMethodSystemId::Instant(frames));
            app.register_agent_tool(
                AgentTool::new(
                    "player_animations",
                    ANIMATIONS,
                    "读取各地图动画的序列位置和图集帧",
                )
                .result_schema_for::<Vec<Frame>>(),
            );
        }
        let recording = app.world_mut().register_system(crate::recording::recording);
        let read = app.world_mut().register_system(state);
        let down = app.world_mut().register_system(key_down);
        let up = app.world_mut().register_system(key_up);
        let press = app.world_mut().register_system(press_key);
        let hero = app.world_mut().register_system(crate::hero::hero);
        let list = app.world_mut().register_system(maps);
        let place = app.world_mut().register_system(place_hero);
        let mut methods = app.world_mut().resource_mut::<RemoteMethods>();
        methods.insert(RECORDING, RemoteMethodSystemId::Instant(recording));
        methods.insert(HERO, RemoteMethodSystemId::Instant(hero));
        methods.insert(MAPS, RemoteMethodSystemId::Instant(list));
        methods.insert(PLACE_HERO, RemoteMethodSystemId::Instant(place));
        methods.insert(STATE, RemoteMethodSystemId::Instant(read));
        methods.insert(KEY_DOWN, RemoteMethodSystemId::Instant(down));
        methods.insert(KEY_UP, RemoteMethodSystemId::Instant(up));
        methods.insert(PRESS_KEY, RemoteMethodSystemId::Instant(press));

        app.register_agent_tool(
            AgentTool::new("player_recording", RECORDING, "录制游玩路线。勇士停稳后用 start 开始，status 查看步数，save 指定名称保存到 replays 目录并结束录制，cancel 放弃本段。")
            .params_schema_for::<crate::recording::Request>()
            .result_schema_for::<crate::recording::Status>(),
        );
        for (name, method, desc) in [
            ("player_key_down", KEY_DOWN, "按下指定键，保持到松开。"),
            ("player_key_up", KEY_UP, "松开指定键。"),
        ] {
            app.register_agent_tool(
                AgentTool::new(name, method, desc)
                    .params_schema_for::<PressKey>()
                    .result_schema_for::<State>(),
            );
        }
        app.register_agent_tool(
            AgentTool::new("player_hero", HERO, "查询当前操控勇士的实体、姓名、实际楼层、坐标、朝向、操作状态、生命和是否有撤回记录。未开局时返回 null。")
            .result_schema_for::<Option<crate::hero::HeroState>>(),
        );
        app.register_agent_tool(
            AgentTool::new("player_maps", MAPS, "查询本局的地图编号和分组路径")
                .result_schema_for::<Vec<Floor>>(),
        );
        app.register_agent_tool(
            AgentTool::new(
                "player_place_hero",
                PLACE_HERO,
                "游玩中直接定位勇士。地图编号来自 player/maps，左下角为 (0, 0)。定位会更新踏板及联动机关，跳过行走伤害和拾取。",
            )
            .params_schema_for::<Landing>()
            .result_schema_for::<Landing>(),
        );
        app.register_agent_tool(
            AgentTool::new(
                "player_state",
                STATE,
                "读取当前界面和选中项。手册返回条目序号，物品返回分类和分类内序号，楼传为预览地图的实体编号，存读档返回操作、档位和提示框状态。",
            )
            .result_schema_for::<State>(),
        )
        .register_agent_tool(
            AgentTool::new(
                "player_press_key",
                PRESS_KEY,
                "点按一次并返回新状态。Backspace 撤回最近一次交互，KeyZ 原地转向，KeyU 选择勇士，KeyG 使用楼传，KeyQ 和 KeyE 切换塔。Escape 或 KeyX 打开菜单或逐层返回，上下键选择，Enter 确认。确认退出会直接结束进程。",
            )
            .params_schema_for::<PressKey>()
            .result_schema_for::<State>(),
        );
    }
}
