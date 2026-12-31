//! 合成两次独立的金属撞击，供 Player 和 Viewer 共用。

use std::{env, f32::consts::TAU, fs, io, path::PathBuf};

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=build.rs");
    strike(
        "blade.wav",
        1.6,
        &[
            (1520., 0.42, 4.),
            (2341., 0.26, 3.),
            (3983., 0.18, 6.),
            (7650., 0.10, 16.),
        ],
    )?;
    strike(
        "bell.wav",
        4.6,
        &[
            (143., 0.21, 0.98),
            (286., 0.24, 1.1),
            (288., 0.11, 1.4),
            (346., 0.09, 1.3),
            (429., 0.09, 1.7),
            (572., 0.13, 1.1),
            (818., 0.07, 2.4),
            (1679., 0.05, 4.),
        ],
    )
}

// 每个分音独立衰减。钟体微小的不对称使相近的两个分音产生拍频。
fn strike(name: &str, length: f32, modes: &[(f32, f32, f32)]) -> io::Result<()> {
    const RATE: u32 = 44100;
    let count = (length * RATE as f32) as u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + count * 2).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    for field in [16, 0x00010001, RATE, RATE * 2, 0x00100002] {
        wav.extend(field.to_le_bytes());
    }
    wav.extend(b"data");
    wav.extend((count * 2).to_le_bytes());
    for i in 0..count {
        let t = i as f32 / RATE as f32;
        let sample: f32 = modes
            .iter()
            .map(|&(hz, amp, damping)| amp * (TAU * hz * t).sin() * (-damping * t).exp())
            .sum();
        let envelope = (t * 320.).min(1.) * ((length - t) * 6.).min(1.);
        wav.extend(((sample * envelope * 32767.) as i16).to_le_bytes());
    }
    let out = env::var_os("OUT_DIR").ok_or_else(|| io::Error::other("缺少音效输出目录"))?;
    fs::write(PathBuf::from(out).join(name), wav)
}
