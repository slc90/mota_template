use crate::Snapshot;
use bevy::prelude::{Resource, Result, World};
use mota_game_audio::BackgroundMusic;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::SystemTime,
};

/// 按档位编号存放本塔的游戏进度。
#[derive(Resource)]
pub struct SaveDirectory(PathBuf);

/// 一个档位中保存的时间和完整进度。
#[derive(Serialize, Deserialize)]
pub struct SavedGame {
    /// 成功写入这份进度时的本机时间。
    pub saved_at: SystemTime,
    /// 本局状态。
    pub snapshot: Snapshot,
    music: BackgroundMusic,
}

impl SavedGame {
    /// 手动存档额外保留当前曲目，录像的起始快照不含音乐。
    pub fn capture(world: &mut World) -> Result<Self> {
        Ok(Self {
            saved_at: SystemTime::now(),
            snapshot: Snapshot::capture(world)?,
            music: *world.resource::<BackgroundMusic>(),
        })
    }

    /// 读档恢复存档时的曲目，保留剧情对地图音乐的更改。
    pub fn restore(self, world: &mut World) -> Result {
        self.snapshot.restore(world)?;
        world.insert_resource(self.music);
        Ok(())
    }
}

impl SaveDirectory {
    /// Player 可执行文件同级的 saves 目录。
    pub fn for_executable(exe: &Path) -> Self {
        Self(exe.with_file_name("saves"))
    }

    fn path(&self, slot: u16) -> PathBuf {
        self.0.join(format!("{slot:04}.sav"))
    }

    /// 只遍历已有文件，按最后写入时间确定最近保存的档位。
    pub fn latest(&self, slots: u16) -> io::Result<Option<u16>> {
        let entries = match fs::read_dir(&self.0) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            other => other?,
        };
        let mut latest = None;
        for item in entries {
            let entry = item?;
            let name = entry.file_name();
            let Some(slot) = name
                .to_str()
                .and_then(|n| n.strip_suffix(".sav"))
                .and_then(|n| n.parse::<u16>().ok())
            else {
                continue;
            };
            if (1..=slots).contains(&slot) && entry.path() == self.path(slot) {
                latest = latest.max(Some((entry.metadata()?.modified()?, slot)));
            }
        }
        Ok(latest.map(|(_, slot)| slot))
    }

    /// 空位返回 None。无法读取或解码的文件仍占用档位。
    pub fn read(&self, slot: u16) -> io::Result<Option<SavedGame>> {
        let bytes = match fs::read(self.path(slot)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
            other => other?,
        };
        postcard::from_bytes(&bytes)
            .map(Some)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
    }

    /// 将完整内容写入同目录的临时文件，完成后替换原存档。
    pub fn write(&self, slot: u16, record: &SavedGame) -> io::Result<()> {
        let bytes = postcard::to_stdvec(record).map_err(io::Error::other)?;
        fs::create_dir_all(&self.0)?;
        let path = self.path(slot);
        let temp = path.with_extension("tmp");
        let mut file = fs::File::create(&temp)?;
        file.write_all(&bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp, path)
    }
}
