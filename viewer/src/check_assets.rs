use std::process::ExitCode;

// 复用素材页的登记目录。一次列出所有缺失或无法识别的文件，便于制作者补齐。
pub(super) fn check() -> ExitCode {
    let mut total = 0;
    let mut failed = 0;
    let mut report = |path: &str, result: bevy::prelude::Result| {
        total += 1;
        if let Err(error) = result {
            failed += 1;
            eprintln!("{path}  {error}");
        }
    };
    for info in mota_image::pictures().items() {
        report(
            &format!("images/{}", info.path),
            info.dimensions().map(drop),
        );
    }
    for info in mota_music::music().items() {
        report(info.path, info.metadata().map(drop));
    }
    for group in [mota_sounds::sounds(), mota_voices::voices()] {
        for info in group.items() {
            report(info.audio.path, info.audio.duration().map(drop));
        }
    }
    println!("已检查 {total} 项素材，{failed} 项异常");
    if failed == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
