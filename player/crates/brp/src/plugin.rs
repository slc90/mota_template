use crate::animation::{Frame, animations};
use crate::maps::{Floor, Landing, maps, place_hero};
use crate::methods::{PressKey, State, press_key, state};
use bevy::prelude::*;
use bevy_brp_extras::{AgentTool, AppAgentToolExt};
use bevy_brp_runtime::BrpRuntimePlugin;
use bevy_remote::{RemoteMethodSystemId, RemoteMethods};

const ANIMATIONS: &str = "player/animations";
const MAPS: &str = "player/maps";
const PLACE_HERO: &str = "player/place_hero";
const STATE: &str = "player/state";
const PRESS_KEY: &str = "player/press_key";

/// 启动两路 BRP，并发布 Player 操作和状态查询。
pub struct PlayerBrpPlugin {
    /// 主世界监听端口。
    pub port: u16,
    /// 渲染世界监听端口。
    pub render_port: u16,
}

impl Plugin for PlayerBrpPlugin {
    fn build(&self, app: &mut App) {
        // 允许通过 world.query 核对实际创建的楼层及其实体身份。
        app.register_type::<mota_map::MapSize>()
            .register_type::<mota_map::GridPosition>()
            .register_type::<mota_map_render::MapSprite>()
            .register_type::<mota_map_index::MapId>()
            .register_type::<mota_map_index::CurrentMap>()
            .register_type::<mota_map_index::InstanceHandle>()
            .add_plugins(BrpRuntimePlugin::with_ports(self.port, self.render_port));
        let read = app.world_mut().register_system(state);
        let press = app.world_mut().register_system(press_key);
        let list = app.world_mut().register_system(maps);
        let place = app.world_mut().register_system(place_hero);
        let frames = app.world_mut().register_system(animations);
        let mut methods = app.world_mut().resource_mut::<RemoteMethods>();
        methods.insert(ANIMATIONS, RemoteMethodSystemId::Instant(frames));
        methods.insert(MAPS, RemoteMethodSystemId::Instant(list));
        methods.insert(PLACE_HERO, RemoteMethodSystemId::Instant(place));
        methods.insert(STATE, RemoteMethodSystemId::Instant(read));
        methods.insert(PRESS_KEY, RemoteMethodSystemId::Instant(press));

        app.register_agent_tool(
            AgentTool::new("player_maps", MAPS, "查询本局的地图编号和分组路径")
                .result_schema_for::<Vec<Floor>>(),
        );
        app.register_agent_tool(
            AgentTool::new(
                "player_place_hero",
                PLACE_HERO,
                "游玩中直接切换地图和勇士落点，地图编号来自 player/maps，左下角为 (0, 0)，不触发交互。",
            )
            .params_schema_for::<Landing>()
            .result_schema_for::<Landing>(),
        );
        app.register_agent_tool(
            AgentTool::new(
                "player_animations",
                ANIMATIONS,
                "读取各地图动画的序列位置和图集帧",
            )
            .result_schema_for::<Vec<Frame>>(),
        );
        app.register_agent_tool(
            AgentTool::new(
                "player_state",
                STATE,
                "读取 Player 当前界面和菜单选中项",
            )
            .result_schema_for::<State>(),
        )
        .register_agent_tool(
            AgentTool::new(
                "player_press_key",
                PRESS_KEY,
                "按一次键并返回新状态。Escape 或 KeyX 开关游戏内菜单，上下键选择，Enter 确认。确认退出会直接结束进程。",
            )
            .params_schema_for::<PressKey>()
            .result_schema_for::<State>(),
        );
    }
}
