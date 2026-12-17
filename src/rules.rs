use crate::data::Hero;

pub fn label(effect: &str) -> &str {
    match effect {
        "hp" => "生命",
        "atk" | "sword" => "攻击",
        "def" | "shield" => "防御",
        "matk" => "魔攻",
        "mdef" => "魔防",
        "cure" => "净化",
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
        let field = match effect {
            "hp" => &mut self.hp,
            "atk" => &mut self.atk,
            "def" => &mut self.def,
            "matk" => &mut self.matk,
            "mdef" => &mut self.mdef,
            "cure" => {
                self.poison = 0;
                self.weak = 0;
                self.curse = 0;
                return "已净化毒、衰弱与诅咒".into();
            }
            "gold" => &mut self.gold,
            "yellow" => &mut self.keys[0],
            "blue" => &mut self.keys[1],
            "red" => &mut self.keys[2],
            "pick" => &mut self.pick,
            "bell" => &mut self.bell,
            "bread" => &mut self.bread,
            "sword" => {
                self.sword = self.sword.saturating_add(1);
                &mut self.atk
            }
            "shield" => {
                self.shield = self.shield.saturating_add(1);
                &mut self.def
            }
            _ => return "未知效果".into(),
        };
        let old = *field;
        *field = old.saturating_add(n);
        format!("{} {:+}", label(effect), *field - old)
    }
}
