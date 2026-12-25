use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{self, Write};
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
        let path = exe.with_file_name("viewer_config").join("config.ron");
        Self::load(&path).map_err(|error| {
            io::Error::new(
                error.kind(),
                format!("无法加载 {}：{error}", path.display()),
            )
        })
    }

    /// 仅在配置文件缺失时创建默认配置。
    /// 已有文件无法读取或校验失败时向上返回错误，避免按默认值意外开启 BRP。
    fn load(path: &Path) -> io::Result<Self> {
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
        for (name, port) in [
            ("brp_port", config.brp_port),
            ("brp_render_port", config.brp_render_port),
        ] {
            if !(1024..=65534).contains(&port) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{name} 必须为 1024 到 65534"),
                ));
            }
        }
        if config.brp_port == config.brp_render_port {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "brp_port 和 brp_render_port 不能相同",
            ));
        }
        Ok(config)
    }
}
