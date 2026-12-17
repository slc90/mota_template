use crate::data::{Floor, N, Tower};
use std::collections::BTreeMap;

/// Only overrides in the viewer. Never write to an active game or a source file.
#[derive(Default)]
pub struct Draft {
    pub brush: Option<char>,
    changes: BTreeMap<(usize, usize), char>,
    undo: Vec<(usize, usize, Option<char>)>,
}
impl Draft {
    pub fn grid(&self, room: &Floor, f: usize) -> Vec<char> {
        let mut grid = room.cells();
        for (&(_, i), &c) in self.changes.range((f, 0)..=(f, usize::MAX)) {
            grid[i] = c;
        }
        grid
    }
    pub fn edit(&mut self, t: &Tower, f: usize, i: usize, a: &str) -> Result<String, String> {
        let room = &t.floors[f];
        let grid = self.grid(room, f);
        let locked = |c: char| "@<>xX~WP*M".contains(c);
        match a {
            "copy" => {
                if locked(grid[i]) {
                    return Err("事件和楼梯请在楼层文件中配置".into());
                }
                self.brush = Some(grid[i]);
                Ok(format!("已取样 {} · 点选目标格后按 V", grid[i]))
            }
            "paste" | "clear" => {
                if locked(grid[i]) {
                    return Err("保留原有楼梯、角色和机关".into());
                }
                let v = if a == "clear" {
                    '.'
                } else {
                    self.brush.ok_or("先选一格并按 C 取样")?
                };
                if grid[i] == v {
                    return Ok("该格已经是相同图块".into());
                }
                let old = self.changes.insert((f, i), v);
                self.undo.push((f, i, old));
                Ok(format!(
                    "已修改草稿 · {} 变为 {v}，Z 撤回",
                    crate::run::coord(i)
                ))
            }
            "undo" => {
                let at = self
                    .undo
                    .iter()
                    .rposition(|(level, _, _)| *level == f)
                    .ok_or("本层没有草稿操作")?;
                let (_, pos, prior) = self.undo.remove(at);
                if let Some(c) = prior {
                    self.changes.insert((f, pos), c);
                } else {
                    self.changes.remove(&(f, pos));
                }
                Ok(format!("已撤回 {} 的改动", crate::run::coord(pos)))
            }
            "export" => {
                let mut value = serde_json::to_value(room).map_err(|e| e.to_string())?;
                value["map"] = serde_json::json!(
                    grid.chunks(N)
                        .map(|row| row.iter().collect::<String>())
                        .collect::<Vec<_>>()
                );
                let stamp = std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_millis();
                let file = format!("drafts/{}-{:02}-{stamp}.json", t.campaign, f + 1);
                let data = serde_json::to_vec_pretty(&value).map_err(|e| e.to_string())?;
                std::fs::create_dir_all("drafts")
                    .and_then(|_| std::fs::write(&file, data))
                    .map_err(|e| e.to_string())?;
                Ok(format!("已另存为 {file}"))
            }
            _ => Err("未知草稿操作".into()),
        }
    }
}
