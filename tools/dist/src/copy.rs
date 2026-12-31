use std::{
    fs::{self, File},
    io::{self, Read},
    path::Path,
};

pub(super) fn changed(source: &Path, target: &Path) -> super::Result<bool> {
    copy_if_changed(source, target).map_err(|error| {
        format!(
            "无法从 {} 发布到 {}，{error}",
            source.display(),
            target.display()
        )
        .into()
    })
}

fn copy_if_changed(source: &Path, target: &Path) -> io::Result<bool> {
    match File::open(target) {
        Ok(existing) => {
            if same_content(File::open(source)?, existing)? {
                return Ok(false);
            }
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
        }
        Err(error) => return Err(error),
    }
    fs::copy(source, target)?;
    Ok(true)
}

// 同大小的文件也可能替换过。逐块比较，不依赖修改时间，也不把整首音乐读进内存。
fn same_content(mut source: File, mut target: File) -> io::Result<bool> {
    let mut remaining = source.metadata()?.len();
    if remaining != target.metadata()?.len() {
        return Ok(false);
    }
    let mut left = [0; 64 * 1024];
    let mut right = [0; 64 * 1024];
    while remaining > 0 {
        let size = remaining.min(left.len() as u64) as usize;
        source.read_exact(&mut left[..size])?;
        target.read_exact(&mut right[..size])?;
        if left[..size] != right[..size] {
            return Ok(false);
        }
        remaining -= size as u64;
    }
    Ok(true)
}
