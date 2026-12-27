use serde::{Deserialize, Serialize};
use std::{io, path::Path};

/// Player 独立保存的本机设置。
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PlayerConfig {
    /// 游戏画面相对于基准尺寸的缩放倍数。
    pub scale_factor: f32,
    /// 是否在开发构建中启动 Bevy 远程调试服务。
    pub brp_enabled: bool,
    /// 主世界的 BRP 端口。
    pub brp_port: u16,
    /// 渲染世界的 BRP 端口。
    pub brp_render_port: u16,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            scale_factor: 1.25,
            brp_enabled: true,
            brp_port: 15704,
            brp_render_port: 15705,
        }
    }
}

impl PlayerConfig {
    /// 从可执行文件旁的 `player_config/config.ron` 读取设置，缺失时创建默认配置。
    pub fn load_for_executable(exe: &Path) -> io::Result<Self> {
        mota_config::load_for_executable(exe, "player_config", Self::validate)
    }

    fn validate(&self) -> io::Result<()> {
        mota_config::validate_scale_factor(self.scale_factor)?;
        mota_config::validate_brp_ports(self.brp_port, self.brp_render_port)
    }
}
