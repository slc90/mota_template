use crate::game::{Game, Page::*};
impl Game {
    pub fn options(&self) -> Vec<String> {
        match self.page {
            Title => {
                let mut v = vec!["开始旅程", "继续旅程", "操作指南"];
                if self.author {
                    v.push("塔楼查看器");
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
            Guide | Book => vec!["返回"],
            _ => vec![],
        }
        .into_iter()
        .map(String::from)
        .collect()
    }
}
