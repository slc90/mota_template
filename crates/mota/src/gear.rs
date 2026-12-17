//! Persistent base stats and inventory. Equipment and readied skills are derived, never baked in.
use serde::{Deserialize, Serialize};

pub fn label(tile: u8) -> &'static str {
    match tile {
        18 => "黄钥匙",
        19 => "蓝钥匙",
        20 => "红药水",
        21 => "攻击宝石",
        22 => "防御宝石",
        23 => "金币袋",
        24 => "补给包",
        25 => "破墙镐",
        26 => "飞行器",
        27 => "重剑",
        28 => "法杖",
        29 => "重甲",
        30 => "法袍",
        31 => "护符",
        _ => "未知道具",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Stance {
    Assault,
    Barrier,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hero {
    pub hp: i32,
    pub atk: i32,
    pub def: i32,
    pub matk: i32,
    pub mdef: i32,
    pub gold: i32,
    pub xp: i32,
    pub level: i32,
    pub energy: i32,
    pub keys: [i32; 2],
    pub supplies: i32,
    pub picks: i32,
    pub flight: bool,
    pub owned: [bool; 5],
    pub equipped: [Option<u8>; 3],
    pub stance: Option<Stance>,
}

impl Default for Hero {
    fn default() -> Self {
        Self {
            hp: 500, atk: 14, def: 9, matk: 0, mdef: 0,
            gold: 0, xp: 0, level: 1, energy: 0, keys: [0; 2],
            supplies: 0, picks: 0, flight: false,
            owned: [false; 5], equipped: [None; 3], stance: None,
        }
    }
}

// (attack, defense, magic attack, shield)
const BONUS: [[i32; 4]; 5] = [
    [4, -1, 0, 0], [1, 0, 2, 0], [-1, 4, 0, 0], [0, 1, 0, 9], [0, -1, 1, 4],
];
const OFFERS: [(&str, i32); 6] = [
    ("生命 +120", 18), ("攻击 +2", 40), ("防御 +2", 40),
    ("魔攻 +1", 45), ("魔防 +4", 35), ("破墙镐 +1", 25),
];

impl Hero {
    pub const LEVEL_XP: i32 = 6;
    pub const SKILL_COST: i32 = 3;
    pub const MAX_ENERGY: i32 = 6;

    pub(crate) fn active(&self) -> Option<Stance> {
        self.stance.filter(|_| self.energy >= Self::SKILL_COST)
    }

    fn stats(&self) -> [i32; 4] {
        let mut bonus = match self.active() {
            Some(Stance::Assault) => [5, 0, 0, 0],
            Some(Stance::Barrier) => [0, 0, 0, 24],
            None => [0; 4],
        };
        for (i, values) in BONUS.iter().enumerate() {
            if self.owned[i] && self.equipped[i / 2] == Some(27 + i as u8) {
                for (sum, value) in bonus.iter_mut().zip(values) {
                    *sum += *value;
                }
            }
        }
        let mut stats = [self.atk, self.def, self.matk, self.mdef];
        for (value, extra) in stats.iter_mut().zip(bonus) {
            *value = value.saturating_add(extra).max(0);
        }
        stats
    }

    pub fn power(&self) -> (i32, i32) {
        let [a, d, _, _] = self.stats();
        (a, d)
    }

    pub fn magic(&self) -> (i32, i32) {
        let [_, _, a, d] = self.stats();
        (a, d)
    }

    pub fn status(&self) -> String {
        let gear = self.equipped.map(|slot| slot.map_or("—", label));
        let skill = match self.active() {
            Some(Stance::Assault) => "强攻+5",
            Some(Stance::Barrier) => "屏障+24",
            None => "未准备",
        };
        format!("{} · {}", gear.join("/"), skill)
    }

    pub fn take(&mut self, tile: u8) -> Result<String, String> {
        let (field, amount) = match tile {
            18 | 19 => (&mut self.keys[(tile - 18) as usize], 1),
            20 => (&mut self.hp, 80),
            21 => (&mut self.atk, 2),
            22 => (&mut self.def, 2),
            23 => (&mut self.gold, 12),
            24 => (&mut self.supplies, 1),
            25 => (&mut self.picks, 1),
            26 => {
                self.flight = true;
                return Ok(format!("获得{} · 永久", label(tile)));
            }
            27..=31 => {
                let i = (tile - 27) as usize;
                self.owned[i] = true;
                let slot = &mut self.equipped[i / 2];
                let action = if slot.is_none() {
                    *slot = Some(tile);
                    "已装备"
                } else {
                    "已拥有"
                };
                return Ok(format!("{action}{}", label(tile)));
            }
            _ => return Err("不是可拾取物品".into()),
        };
        *field = field.checked_add(amount).ok_or("已达上限")?;
        Ok(format!("{} +{amount}", label(tile)))
    }

    pub fn can_fly(&self) -> bool {
        self.flight
    }

    pub fn dig(&mut self) -> Result<(), String> {
        if self.picks <= 0 {
            return Err("缺少破墙镐".into());
        }
        self.picks -= 1;
        Ok(())
    }

    pub fn bag(&self) -> Vec<String> {
        let mut rows = vec![format!("补给包 ×{} · 生命 +100", self.supplies)];
        for (skill, text) in [(Stance::Assault, "强攻 攻+5"), (Stance::Barrier, "屏障 魔防+24")] {
            let state = if self.active() == Some(skill) { "取消" } else { "准备" };
            rows.push(format!("{state}{text} · 3能量"));
        }
        for (i, values) in BONUS.iter().enumerate() {
            let tile = 27 + i as u8;
            let state = if !self.owned[i] {
                "未获得"
            } else if self.equipped[i / 2] == Some(tile) {
                "卸下"
            } else {
                "装备"
            };
            let mut text = format!("{state}{}", label(tile));
            for (name, &value) in ["攻", "防", "魔攻", "魔防"].into_iter().zip(values) {
                if value != 0 {
                    text.push_str(&format!(" {name}{value:+}"));
                }
            }
            rows.push(text);
        }
        rows
    }

    pub fn preview_item(&self, index: usize) -> Result<Self, String> {
        let mut next = self.clone();
        next.use_item(index)?;
        Ok(next)
    }

    pub fn use_item(&mut self, index: usize) -> Result<String, String> {
        match index {
            0 => {
                if self.supplies <= 0 {
                    return Err("缺少补给包".into());
                }
                self.hp = self.hp.checked_add(100).ok_or("生命已达上限")?;
                self.supplies -= 1;
                Ok("使用补给包 · 生命 +100".into())
            }
            1 | 2 => {
                let skill = if index == 1 { Stance::Assault } else { Stance::Barrier };
                if self.stance == Some(skill) {
                    self.stance = None;
                    return Ok("取消技能 · 不消耗能量".into());
                }
                if self.energy < Self::SKILL_COST {
                    return Err("需要 3 能量".into());
                }
                self.stance = Some(skill);
                let name = if skill == Stance::Assault { "强攻" } else { "屏障" };
                Ok(format!("已准备{name} · 下场胜利消耗 3 能量"))
            }
            3..=7 => {
                let i = index - 3;
                if !self.owned[i] {
                    return Err("尚未获得该装备".into());
                }
                let tile = 27 + i as u8;
                let slot = &mut self.equipped[i / 2];
                *slot = if *slot == Some(tile) { None } else { Some(tile) };
                let action = if slot.is_some() { "装备" } else { "卸下" };
                Ok(format!("{action}{}", label(tile)))
            }
            _ => Err("无效背包索引".into()),
        }
    }

    pub fn shop(&self) -> Vec<String> {
        OFFERS.iter().map(|(name, cost)| format!("{name} · {cost}金")).collect()
    }

    pub fn preview_buy(&self, index: usize) -> Result<Self, String> {
        let mut next = self.clone();
        next.buy(index)?;
        Ok(next)
    }

    pub fn buy(&mut self, index: usize) -> Result<String, String> {
        let &(name, cost) = OFFERS.get(index).ok_or("无效商品索引")?;
        if self.gold < cost {
            return Err(format!("还差 {} 金", cost - self.gold.max(0)));
        }
        let (field, amount) = match index {
            0 => (&mut self.hp, 120),
            1 => (&mut self.atk, 2),
            2 => (&mut self.def, 2),
            3 => (&mut self.matk, 1),
            4 => (&mut self.mdef, 4),
            5 => (&mut self.picks, 1),
            _ => unreachable!(),
        };
        *field = field.checked_add(amount).ok_or("已达上限")?;
        self.gold -= cost;
        Ok(format!("{name} · 金币 -{cost}"))
    }

    pub(crate) fn reward(&mut self, gold: i32, xp: i32) -> i32 {
        if self.active().is_some() {
            self.energy -= Self::SKILL_COST;
        }
        self.stance = None;
        self.energy = self.energy.clamp(0, Self::MAX_ENERGY - 1) + 1;
        self.gold = self.gold.saturating_add(gold);
        let total = i64::from(self.xp.max(0)) + i64::from(xp);
        self.xp = (total % i64::from(Self::LEVEL_XP)) as i32;
        let levels = (total / i64::from(Self::LEVEL_XP)) as i32;
        self.level = self.level.saturating_add(levels);
        self.atk = self.atk.saturating_add(levels);
        self.def = self.def.saturating_add(levels);
        self.hp = self.hp.saturating_add(levels.saturating_mul(40));
        levels
    }
}
