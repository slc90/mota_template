use crate::{data::*, run::Run};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub struct Saves(pub PathBuf);
impl Saves {
    fn path(&self, manual: bool) -> PathBuf {
        self.0.join(if manual {
            "bookmark.json"
        } else {
            "continue.json"
        })
    }
    pub fn exists(&self, manual: bool) -> bool {
        self.path(manual).is_file()
    }
    pub fn write(&self, r: &Run, manual: bool) -> Result<(), String> {
        let path = self.path(manual);
        let tmp = path.with_extension("tmp");
        let data = serde_json::to_vec(r).map_err(|e| e.to_string())?;
        fs::create_dir_all(&self.0)
            .and_then(|_| fs::write(&tmp, data))
            .and_then(|_| fs::rename(tmp, path))
            .map_err(|_| "存档写入失败，请检查目录权限".into())
    }
    pub fn read(&self, t: &Tower, manual: bool) -> Result<Run, String> {
        let bytes = fs::read(self.path(manual)).map_err(|_| "这个存档位还是空的")?;
        let run: Run = serde_json::from_slice(&bytes).map_err(|_| "存档文件无法读取")?;
        Self::validate(&run, t)?;
        Ok(run)
    }
    pub(crate) fn validate(run: &Run, t: &Tower) -> Result<(), String> {
        Self::validate_stats(run, t)?;
        let valid = run.grids.len() == t.floors.len()
            && run.grids.iter().zip(&t.floors).all(|(grid, room)| {
                grid.len() == CELLS
                    && grid
                        .iter()
                        .zip(room.cells())
                        .all(|(&v, c)| v == c || v == '.')
            });
        if !valid {
            return Err("存档地图不匹配".into());
        }
        Ok(())
    }
    pub(crate) fn validate_stats(run: &Run, t: &Tower) -> Result<(), String> {
        let h = &run.hero;
        let valid = run.version == t.book.version
            && run.high < t.floors.len()
            && run.floor <= run.high
            && run.pos < CELLS
            && run.hero.hp > 0
            && run.steps < u32::MAX - 200
            && run.fights < u32::MAX - 200
            && (0..=1_000_000).contains(&run.upgrades)
            && [
                h.hp, h.atk, h.def, h.mdef, h.matk, h.gold, h.bread, h.pick, h.bell, h.sword,
                h.shield, h.poison, h.weak, h.curse,
            ]
            .into_iter()
            .chain(h.keys)
            .all(|v| (0..=100_000_000).contains(&v))
            && run.events.len() <= 8
            && run.events.iter().all(|s| s.len() <= 16384);
        if !valid {
            return Err("进度与当前塔不匹配，请重新启程".into());
        }
        Ok(())
    }
}
// A portable build resolves data relative to its executable, not the shell.
pub fn find_root() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let root = exe.parent().unwrap();
    if root.join("assets/Duskbell.mota").is_file() {
        std::env::set_current_dir(root).map_err(|e| e.to_string())?;
    } else if !Path::new("assets/Duskbell.mota").is_file() {
        let dir = root
            .ancestors()
            .take(4)
            .find(|d| d.join("assets/Duskbell.mota").is_file())
            .ok_or("找不到 assets/Duskbell.mota")?;
        std::env::set_current_dir(dir).map_err(|e| e.to_string())?;
    }
    Ok(())
}
