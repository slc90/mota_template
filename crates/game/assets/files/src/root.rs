use std::{io, path::PathBuf};

/// 开发时直接使用工作区的原件，发布时从程序旁的 assets 目录读取。
pub fn root() -> io::Result<PathBuf> {
    if cfg!(debug_assertions) {
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../../assets"))
    } else {
        Ok(std::env::current_exe()?.with_file_name("assets"))
    }
}
