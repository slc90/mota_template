use crate::{
    data::Tower,
    game::{Game, Page::*},
    run::Run,
};
use std::path::{Path, PathBuf};
impl Game {
    pub fn asset_root(&self) -> PathBuf {
        self.tower
            .project
            .path
            .parent()
            .unwrap_or(Path::new("."))
            .to_owned()
    }
    pub fn open_project(&mut self, campaign: &str) -> Result<(), String> {
        if self.page != Title
            && self.page != Towers
            && !(self.page == View && (self.studio || self.return_to == Title))
        {
            return Err("先回标题再更换或重读工程，避免覆盖旅程".into());
        }
        self.flush();
        let mut tower = Tower::open(&self.tower.project.path, campaign)?;
        if tower.project.plugins != self.tower.project.plugins {
            return Err("插件清单有变动，请重新启动工程".into());
        }
        tower.hooks = self.tower.hooks;
        let run = Run::new(&tower);
        let mut slot = Self::slot(&tower, self.agent);
        if self.agent && self.author {
            slot.0.push("debug");
        }
        self.saves = slot;
        self.tower = tower;
        self.run = run;
        self.browser = Default::default();
        self.draft = Default::default();
        self.time = Default::default();
        self.view_floor = 0;
        self.focus = self.run.pos;
        self.cursor = 0;
        self.notice = format!("已载入 · {}", self.tower.book.title);
        Ok(())
    }
    pub fn reload_project(&mut self) -> Result<(), String> {
        let f = self.view_floor;
        let i = self.focus;
        self.open_project(&self.tower.campaign.clone())?;
        self.view_floor = f.min(self.tower.floors.len() - 1);
        self.focus = i;
        Ok(())
    }
    pub fn open_file(&mut self, path: &Path) -> Result<(), String> {
        if !self.studio || self.agent {
            return Err("请在独立查看器打开项目".into());
        }
        if !path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("mota"))
        {
            return Err("请选择 .mota 工程".into());
        }
        let _tower = Tower::open(path, "")?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        // A fresh asset server prevents stale handles after swapping projects.
        std::process::Command::new(exe)
            .arg("--viewer")
            .arg(path)
            .spawn()
            .map_err(|e| e.to_string())?;
        self.quit = true;
        Ok(())
    }
    pub(crate) fn viewer_action(&mut self, a: &str) -> Result<(), String> {
        match a {
            "project" if self.studio && !self.agent => {
                if let Some(path) = crate::picker::pick()? {
                    self.open_file(&path)?;
                }
            }
            "quit" if self.studio => self.quit = true,
            "view" if !self.studio => {
                self.browser.preview.clear();
                self.open(self.return_to);
            }
            _ if self.studio && a.starts_with("campaign:") => self.open_project(&a[9..])?,
            _ => crate::viewer::control(self, a)?,
        }
        Ok(())
    }
}
