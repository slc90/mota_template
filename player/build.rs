//! 从同一张 PNG 生成 Windows 文件图标，并把原图路径交给 Player。

use image::{
    ExtendedColorType,
    codecs::ico::{IcoEncoder, IcoFrame},
    imageops::{FilterType, resize},
};
use std::{env, error::Error, fs, path::PathBuf};

const ICON: &str = "../assets/images/items/yellow_key.png";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed={ICON}");
    println!("cargo::rustc-env=PLAYER_ICON={ICON}");

    let source = image::open(ICON)?.into_rgba8();
    let mut frames = Vec::new();
    for size in [16, 24, 32, 48, 64, 128, 256] {
        let pixels = resize(&source, size, size, FilterType::Nearest);
        frames.push(IcoFrame::as_png(
            &pixels,
            size,
            size,
            ExtendedColorType::Rgba8,
        )?);
    }
    let icon = PathBuf::from(env::var("OUT_DIR")?).join("Player.ico");
    let mut bytes = Vec::new();
    IcoEncoder::new(&mut bytes).encode_images(&frames)?;
    // Widgetry 将 ICO 注册为构建输入。内容相同时保留时间戳，避免下次发布再次链接。
    if !fs::read(&icon).is_ok_and(|existing| existing == bytes) {
        fs::write(&icon, bytes)?;
    }
    bevy_widgetry_app_icon_build::set_exe_icon(icon)?;
    Ok(())
}
