use serde::{Serialize, de::DeserializeOwned};
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// 读取可执行文件旁指定子目录中的 config.ron。仅在文件缺失时创建默认配置。
pub fn load_for_executable<T: Default + DeserializeOwned + Serialize>(
    exe: &Path,
    directory: &str,
    validate: fn(&T) -> io::Result<()>,
) -> io::Result<T> {
    let path = exe.with_file_name(directory).join("config.ron");
    load(&path, validate).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("无法加载 {}：{error}", path.display()),
        )
    })
}

/// 将完整的本机配置写回加载时使用的文件。
pub fn save_for_executable(exe: &Path, directory: &str, config: &impl Serialize) -> io::Result<()> {
    let path = exe.with_file_name(directory).join("config.ron");
    fs::write(&path, encode(config)?).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("无法保存 {}：{error}", path.display()),
        )
    })
}

fn encode(config: &impl Serialize) -> io::Result<String> {
    ron::ser::to_string_pretty(config, ron::ser::PrettyConfig::default()).map_err(io::Error::other)
}

fn load<T: Default + DeserializeOwned + Serialize>(
    path: &Path,
    validate: fn(&T) -> io::Result<()>,
) -> io::Result<T> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            let config = T::default();
            validate(&config)?;
            let text = encode(&config)?;
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            // 即使另一个进程抢先创建了配置，也不覆盖它写入的内容。
            fs::File::create_new(path)?.write_all(text.as_bytes())?;
            return Ok(config);
        }
        Err(error) => return Err(error),
    };
    let config =
        ron::from_str(&text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    validate(&config)?;
    Ok(config)
}
