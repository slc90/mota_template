use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Viewer 独立保存的本机设置。拒绝未知字段，避免拼错配置项后静默失效。
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ViewerConfig {
    /// 界面缩放倍数，与地图画布的缩放相互独立。
    pub scale_factor: f32,
    /// 是否启动 Bevy 远程调试服务。
    pub brp_enabled: bool,
    /// 主世界的 BRP 端口，渲染世界默认使用 15703。
    pub brp_port: u16,
}

impl Default for ViewerConfig {
    fn default() -> Self {
        Self {
            scale_factor: 1.25,
            brp_enabled: true,
            brp_port: 15702,
        }
    }
}

impl ViewerConfig {
    /// 仅在配置文件缺失时创建默认配置。
    /// 已有文件无法读取或校验失败时向上返回错误，避免按默认值意外开启 BRP。
    pub fn load(path: &Path) -> io::Result<Self> {
        let text = match fs::read_to_string(path) {
            Ok(text) => text,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                let config = Self::default();
                let text = ron::ser::to_string_pretty(&config, ron::ser::PrettyConfig::default())
                    .map_err(io::Error::other)?;
                if let Some(parent) = path.parent() {
                    fs::create_dir_all(parent)?;
                }
                // 若另一个 Viewer 已抢先创建配置，保留它写入的内容。
                fs::File::create_new(path)?.write_all(text.as_bytes())?;
                return Ok(config);
            }
            Err(error) => return Err(error),
        };
        let config: Self = ron::from_str(&text)
            .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
        if ![1.0, 1.25, 1.5, 2.0].contains(&config.scale_factor) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "scale_factor 必须为 1.0、1.25、1.5 或 2.0",
            ));
        }
        if !(1024..=65534).contains(&config.brp_port) || config.brp_port == 15703 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "brp_port 必须为 1024 到 65534，15703 留给渲染端口",
            ));
        }
        Ok(config)
    }
}
