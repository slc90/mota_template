use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::{io, path::Path};

const DIRECTORY: &str = "player_config";

/// 音乐、音效和语音每次调节的百分点数。
pub const VOLUME_STEP: u8 = 10;

/// Player 独立保存的本机设置。
#[derive(Resource, Reflect, Deserialize, Serialize)]
#[reflect(Resource)]
#[serde(deny_unknown_fields)]
pub struct PlayerConfig {
    /// 游戏画面相对于基准尺寸的缩放倍数。
    pub scale_factor: f32,
    /// 音乐音量百分比，零表示静音。
    pub music_volume: u8,
    /// 音效音量百分比，零表示静音。
    pub sound_volume: u8,
    /// 对话和手册回听的音量百分比。
    pub voice_volume: u8,
    /// 在地图上显示预计战斗损失。
    pub show_map_damage: bool,
    /// 在地图上显示攻击临界。
    pub show_attack_critical: bool,
    /// 在可通行的方格显示行走伤害。
    pub show_walk_damage: bool,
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
            music_volume: 100,
            sound_volume: 100,
            voice_volume: 100,
            show_map_damage: true,
            show_attack_critical: true,
            show_walk_damage: true,
            brp_enabled: true,
            brp_port: 15704,
            brp_render_port: 15705,
        }
    }
}

impl PlayerConfig {
    /// 从可执行文件旁的 `player_config/config.ron` 读取设置，缺失时创建默认配置。
    pub fn load_for_executable(exe: &Path) -> io::Result<Self> {
        mota_config::load_for_executable(exe, DIRECTORY, Self::validate)
    }

    /// 将游戏设置与原有 BRP 配置一起写回本机。
    pub fn save(&self) -> io::Result<()> {
        mota_config::save_for_executable(&std::env::current_exe()?, DIRECTORY, self)
    }

    fn validate(&self) -> io::Result<()> {
        mota_config::validate_scale_factor(self.scale_factor)?;
        for (name, volume) in [
            ("music_volume", self.music_volume),
            ("sound_volume", self.sound_volume),
            ("voice_volume", self.voice_volume),
        ] {
            if volume > 100 || !volume.is_multiple_of(VOLUME_STEP) {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    format!("{name} 必须为 0 到 100 之间的 {VOLUME_STEP} 的倍数"),
                ));
            }
        }
        mota_config::validate_brp_ports(self.brp_port, self.brp_render_port)
    }
}
