use std::{
    collections::BTreeSet,
    path::{Component, Path, PathBuf},
};

/// 检查工程登记的全部素材。列出所有异常，检查通过后返回去重的外部文件相对路径。
pub fn check() -> Option<BTreeSet<PathBuf>> {
    let mut files = BTreeSet::new();
    let mut total = 0;
    let mut failed = 0;
    let mut inspect = |path: &Path, probe: &dyn Fn() -> bevy::prelude::Result| {
        total += 1;
        // 文件清单也用于拼接发布目标，禁止绝对路径和越出素材目录的路径。
        if !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        {
            failed += 1;
            eprintln!("{}  素材路径必须相对于 assets 目录", path.display());
        } else if files.insert(path.to_owned())
            && let Err(error) = probe()
        {
            failed += 1;
            // Bevy 的调试错误附带调用栈，文件清单只显示首行原因。
            let message = error.to_string();
            eprintln!(
                "{}  {}",
                path.display(),
                message.lines().next().unwrap_or_default()
            );
        }
    };
    for info in mota_image::pictures().items() {
        inspect(&Path::new("images").join(info.path), &|| {
            info.dimensions().map(drop)
        });
    }
    for info in mota_music::music().items() {
        inspect(Path::new(info.path), &|| info.metadata().map(drop));
    }
    let mut synthesized = 0;
    for group in [mota_sounds::sounds(), mota_voices::voices()] {
        for info in group.items() {
            if let Some(path) = info.audio.file_path() {
                inspect(Path::new(path), &|| info.audio.duration().map(drop));
            } else {
                synthesized += 1;
            }
        }
    }
    println!(
        "已检查 {} 项素材，{failed} 项异常（{} 个外部文件，{synthesized} 项合成音效）",
        total + synthesized,
        files.len()
    );
    (failed == 0).then_some(files)
}
