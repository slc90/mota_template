use crate::data::{Enemy, Hero};
use serde::Serialize;

#[derive(Serialize, Clone, Copy)]
pub struct Battle {
    pub rounds: i32,
    pub loss: i32,
    pub hit: i32,
    pub counter: i32,
    pub safe: bool,
}

impl Enemy {
    // Both preview and resolution read exactly this calculation.
    pub fn forecast(&self, h: &Hero) -> Option<Battle> {
        let hit = h.atk - self.4;
        if hit <= 0 {
            return None;
        }
        let rounds = 1 + (self.2 - 1) / hit;
        let counters = rounds - 1 + i32::from(self.6 == "先攻");
        let counter = if self.6 == "魔法" {
            self.3
        } else {
            (self.3 - h.def).max(0)
        };
        let loss = counters * counter;
        Some(Battle {
            rounds,
            loss,
            hit,
            counter,
            safe: h.hp > loss,
        })
    }
    pub fn damage(&self, h: &Hero) -> String {
        self.forecast(h)
            .map(|b| b.loss.to_string())
            .unwrap_or_else(|| "破不了防".into())
    }
}

pub fn label(effect: &str) -> &str {
    match effect {
        "hp" => "生命",
        "atk" | "sword" => "攻击",
        "def" | "shield" => "防御",
        "gold" => "金币",
        "yellow" => "黄钥匙",
        "blue" => "蓝钥匙",
        "red" => "红钥匙",
        "bread" => "面包",
        "pick" => "破墙镐",
        "bell" => "收集",
        _ => "未知",
    }
}

impl Hero {
    pub fn give(&mut self, effect: &str, n: i32) -> String {
        match effect {
            "hp" => self.hp += n,
            "atk" => self.atk += n,
            "def" => self.def += n,
            "gold" => self.gold += n,
            "yellow" => self.keys[0] += n,
            "blue" => self.keys[1] += n,
            "red" => self.keys[2] += n,
            "pick" => self.pick += n,
            "bell" => self.bell += n,
            "bread" => self.bread += n,
            "sword" => {
                self.sword += 1;
                self.atk += n;
            }
            "shield" => {
                self.shield += 1;
                self.def += n;
            }
            _ => return "未知效果".into(),
        }
        format!("{} +{n}", label(effect))
    }
}
