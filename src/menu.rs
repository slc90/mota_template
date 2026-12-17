use crate::game::{Game, Page::*};
impl Game {
    pub fn options(&self) -> Vec<String> {
        match self.page {
            Title => {
                let mut v = vec!["开始旅程", "继续旅程", "操作指南"];
                if self.author {
                    v.push("塔楼查看器");
                }
                v.push("切换塔楼");
                if self.tower.hooks.history && (!self.agent || self.author) {
                    v.push("回放收藏");
                }
                v.push("退出游戏");
                v
            }
            Confirm => vec!["保留原进度", "重新启程"],
            Pause => {
                let mut v = vec!["回到塔中", "手动存档", "读取存档", "操作指南"];
                if self.author {
                    v.push("塔楼查看器");
                }
                if self.tower.hooks.history {
                    v.extend(["时间机器", "导出回放"]);
                }
                v.push("返回标题");
                v
            }
            Shop => {
                return self
                    .tower
                    .book
                    .shop
                    .iter()
                    .map(|o| format!("{}   /   {} G", o.0, self.run.price(o)))
                    .collect();
            }
            Talk => {
                if self.run.grid()[self.talk_at] == 'P' {
                    vec![self.tower.book.finale.action.as_str()]
                } else if self.room().gifts.is_empty() {
                    vec!["继续前行"]
                } else {
                    return self
                        .room()
                        .gifts
                        .iter()
                        .map(|k| format!("收下{}", self.tower.book.items[k].0))
                        .collect();
                }
            }
            Fly => {
                return (0..=self.run.high)
                    .map(|i| format!("{:02}F   {}", i + 1, self.tower.floors[i].name))
                    .collect();
            }
            End => vec![self.tower.book.finale.back.as_str(), "返回标题"],
            Book => {
                return crate::combat::entries(&self.tower, &self.run)
                    .into_iter()
                    .map(|i| {
                        format!(
                            "{} · {}",
                            crate::run::coord(i),
                            self.tower.book.enemies[&self.run.grid()[i]].0
                        )
                    })
                    .collect();
            }
            Towers => {
                return self
                    .tower
                    .project
                    .labels
                    .iter()
                    .map(|(id, text)| format!("{text}    /    {id}"))
                    .collect();
            }
            Replays => {
                return self
                    .time
                    .library
                    .iter()
                    .map(|p| {
                        if *p == self.timeline_path(false) {
                            "自动记录    /    上次旅程".into()
                        } else {
                            let name = p.file_stem().unwrap_or_default().to_string_lossy();
                            match name.as_ref() {
                                "Lumi-Dusk" => "Lumi    /    暮钟塔 · 两个结局".into(),
                                "Lumi-Echo" => "Lumi    /    回声试场 · 桥上分岔".into(),
                                "Lumi-Star" => "Lumi    /    拾星塔 · 星光入瓶".into(),
                                _ => name.chars().take(40).collect(),
                            }
                        }
                    })
                    .collect();
            }
            Guide => vec!["返回"],
            _ => vec![],
        }
        .into_iter()
        .map(String::from)
        .collect()
    }
}
