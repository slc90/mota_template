//! 检查本塔的素材，构建并发布可独立运行的 Player。

mod copy;

use std::{
    env,
    error::Error,
    path::PathBuf,
    process::{Command, ExitCode, Stdio},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> ExitCode {
    match publish() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("发布失败，{error}");
            ExitCode::FAILURE
        }
    }
}

fn publish() -> Result<()> {
    let mut args = env::args_os().skip(1);
    let destination = args.next().map(PathBuf::from);
    if let Some(path) = &destination
        && (path == std::path::Path::new("--help") || path == std::path::Path::new("-h"))
    {
        println!(
            "cargo dist [输出目录]\n检查素材并发布 Player，默认输出到 Cargo 的 release 目录。"
        );
        return Ok(());
    }
    if args.next().is_some()
        || destination
            .as_ref()
            .is_some_and(|p| p.as_os_str().is_empty())
    {
        return Err("用法为 cargo dist [输出目录]".into());
    }

    let files = mota_asset_catalog::check().ok_or("请先修复以上素材问题")?;
    let source = mota_asset_files::root()?;
    let player = build_player()?;
    let directory = match destination {
        Some(path) => {
            let directory = env::current_dir()?.join(path);
            copy::changed(&player, &directory.join("Player.exe"))?;
            directory
        }
        None => player.parent().ok_or("找不到构建目录")?.to_owned(),
    };

    let assets = directory.join("assets");
    let mut updated = 0;
    for path in &files {
        if copy::changed(&source.join(path), &assets.join(path))? {
            updated += 1;
        }
    }
    println!(
        "发布完成，素材更新 {updated} 个，未变化 {} 个",
        files.len() - updated
    );
    println!("{}", directory.display());
    Ok(())
}

// 只构建游戏，避免 Viewer 的动态链接特性和开发用 BRP 进入发布版本。
// 取 Cargo 实际生成的可执行文件路径，支持自定义 target 目录。
fn build_player() -> Result<PathBuf> {
    let output = Command::new(env!("CARGO"))
        .args([
            "build",
            "--release",
            "--no-default-features",
            "-p",
            "mota_player",
            "--bin",
            "Player",
            "--message-format=json-render-diagnostics",
        ])
        .stderr(Stdio::inherit())
        .output()?;
    if !output.status.success() {
        return Err("Player 构建失败".into());
    }
    for line in output
        .stdout
        .split(|&b| b == b'\n')
        .filter(|line| !line.is_empty())
    {
        let message: serde_json::Value = serde_json::from_slice(line)?;
        if message["reason"] == "compiler-artifact"
            && message["target"]["name"] == "Player"
            && let Some(path) = message["executable"].as_str()
        {
            return Ok(PathBuf::from(path));
        }
    }
    Err("Cargo 未返回 Player 的可执行文件路径".into())
}
