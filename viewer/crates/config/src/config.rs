use serde::{Deserialize, Serialize};
use std::io;
use std::path::Path;

/// Viewer 独立保存的本机设置。拒绝未知字段，避免拼错配置项后静默失效。
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ViewerConfig {
    /// 界面缩放倍数，与地图画布的缩放相互独立。
    pub scale_factor: f32,
    /// 是否启动 Bevy 远程调试服务。
    pub brp_enabled: bool,
    /// 主世界的 BRP 端口，默认为 15702。
    pub brp_port: u16,
    /// 渲染世界的 BRP 端口，默认为 15703。
    pub brp_render_port: u16,
}

impl Default for ViewerConfig {
    fn default() -> Self {
        Self {
            scale_factor: 1.25,
            brp_enabled: true,
            brp_port: 15702,
            brp_render_port: 15703,
        }
    }
}

impl ViewerConfig {
    /// 读取可执行文件所在目录下的 `viewer_config/config.ron`，缺失时创建默认配置。
    pub fn load_for_executable(exe: &Path) -> io::Result<Self> {
        mota_config::load_for_executable(exe, "viewer_config", Self::validate)
    }

    fn validate(&self) -> io::Result<()> {
        mota_config::validate_scale_factor(self.scale_factor)?;
        mota_config::validate_brp_ports(self.brp_port, self.brp_render_port)
    }
}
