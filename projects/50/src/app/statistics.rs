use super::*;
use crate::model::Prompt;
use std::collections::BTreeMap;

// Registered by project/functions.js: drawStatistics. Other pickups are not counted.
const IDS: &str = "yellowDoor blueDoor redDoor greenDoor steelDoor
    yellowKey blueKey redKey greenKey steelKey redGem blueGem greenGem yellowGem
    redPotion bluePotion greenPotion yellowPotion superPotion pickaxe bomb centerFly
    icePickaxe freezeBadge earthquake upFly downFly jumpShoes lifeWand poisonWine
    weakWine curseWine superWine sword1 sword2 sword3 sword4 sword5
    shield1 shield2 shield3 shield4 shield5";

fn summary(s: &State, d: &Data, scope: &str, include: impl Fn(usize) -> bool) -> String {
    let (mut monsters, mut money) = (0, 0);
    let mut counts = BTreeMap::new();
    for (f, floor) in d.floors.iter().enumerate() {
        if !include(f) || (f != s.f && floor["cannotViewMap"] == true) {
            continue;
        }
        for y in 1..=11 {
            for x in 1..=11 {
                let n = s.tile(f, x, y);
                let id = d.id(n);
                if d.class(n).starts_with("enemy") {
                    monsters += 1;
                    money += s.enemy(d, id)["money"].as_i64().unwrap_or(0);
                } else if d.class(n) == "items" || id.ends_with("Door") {
                    let floors = counts.entry(id).or_insert_with(BTreeMap::new);
                    *floors.entry(f).or_insert(0i64) += 1;
                }
            }
        }
    }
    let mut text = format!("{scope}地图中：\n共有怪物{monsters}个，总金币数{money}。\n");
    let (mut hp, mut atk, mut def) = (0, 0, 0);
    for group in ["doors", "items", "tools", "constants", "equips"] {
        let mut entries = Vec::new();
        for id in IDS.split_whitespace() {
            let Some(floors) = counts.get(id) else {
                continue;
            };
            let item = &d.items[id];
            let class = if id.ends_with("Door") {
                "doors"
            } else {
                item["cls"].as_str().unwrap_or("")
            };
            if class != group {
                continue;
            }
            let name = item["name"]
                .as_str()
                .or_else(|| d.maps[d.num(id).to_string()]["name"].as_str())
                .unwrap_or(id);
            let mut entry = format!("{name}{}个", floors.values().sum::<i64>());
            if class == "items" && id != "superPotion" {
                // One isolated pickup per floor and item, preserving each floor's ratio.
                let mut bonus = String::new();
                for (&f, &count) in floors {
                    let mut copy = s.clone();
                    copy.f = f;
                    crate::combat::take(&mut copy, d, id, -1, -1);
                    hp += (copy.hp - s.hp) * count;
                    atk += (copy.atk - s.atk) * count;
                    def += (copy.def - s.def) * count;
                    if id.starts_with("sword") {
                        bonus = format!("({}攻击)", copy.atk - s.atk);
                    } else if id.starts_with("shield") {
                        bonus = format!("({}防御)", copy.def - s.def);
                    }
                }
                entry.push_str(&bonus);
            }
            entries.push(entry);
        }
        if !entries.is_empty() {
            text.push('\n');
            text.push_str(&entries.join("，"));
            text.push('。');
        }
    }
    text.push_str(&format!(
        "\n共加生命值{hp}点，攻击{atk}点，防御{def}点，护盾0点。"
    ));
    text
}

impl Game {
    pub(super) fn open_stats(&mut self) {
        self.opening(Panel::Stats);
        let s = self.h.state();
        let past = self.h.past();
        let directions = past.iter().filter(|a| a.direction().is_some()).count();
        let flights = past.iter().filter(|a| matches!(a, Action::Fly(_))).count();
        let direct = past
            .iter()
            .filter(|a| matches!(a, Action::Direct(..)))
            .count();
        self.statistics = vec![
            summary(s, &self.d, "全塔", |_| true),
            summary(s, &self.d, "当前", |f| f == s.f),
            summary(s, &self.d, "标记（浏览地图时B键或左下角）", |f| self.marked.contains(&f)),
            format!("\t[当前记录]已到过{}个楼层。当前路线共{}次操作，其中方向操作{directions}次，楼层跳跃{flights}次，瞬间移动{direct}次。\n\n方向操作也可能只是转向或碰墙，不等于实际步数。\n\n未单独记录步数、游戏时长、血瓶恢复量、击杀数、累计所得金币和所受伤害。", s.visited.len(), past.len()),
            "\t[说明]1. 地图数据统计的效果仅模拟当前立刻获得该道具的效果。\n2. 除当前层外，不会计算“不可被浏览地图”的隐藏层。\n3. 仅统计地图上已显示的怪物、门和指定道具，不预先计算事件奖励。\n4. 道具不会统计通过插入事件或使用道具实现的效果。\n5. 所有统计信息仅供参考。".into(),
        ];
    }

    pub(super) fn stats_input(&mut self, cmd: &str) {
        match cmd {
            "back" | "book" => self.resume(),
            "up" | "left" | "prev" => self.cursor = self.cursor.saturating_sub(1),
            "ok" | "wait" | "down" | "right" | "next" | "stats" => {
                self.cursor += 1;
                if self.cursor >= self.statistics.len() {
                    self.resume();
                }
            }
            _ => {}
        }
    }

    pub(super) fn draw_stats(&self, a: &mut Art) {
        if let Some(text) = self.statistics.get(self.cursor) {
            let prompt = Prompt {
                text: text.clone(),
                choices: vec![],
            };
            dialog::prompt(a, &self.v, &self.d, &prompt, 0, 0);
        }
    }
}
