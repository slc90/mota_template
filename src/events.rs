use crate::{data::*, run::Run};

pub enum Event {
    Sound(&'static str),
    Talk(usize),
    Shop,
}

impl Run {
    // The caller keeps a snapshot and rolls the entire click back if rejected.
    pub fn travel(&mut self, t: &Tower, i: usize) -> Result<Event, String> {
        let path = self.route(i).ok_or("先靠近目标，清理沿途障碍")?;
        let f = self.floor;
        let level = &t.floors[f];
        let c = self.grid()[i];
        let talking = matches!(c, 'M' | 'W' | 'P');
        let mut loss = 0;
        for &step in path.iter().skip(1) {
            if talking && step == i {
                break;
            }
            self.pos = step;
            self.steps = self.steps.saturating_add(1);
            let cost = t.harm(self, step);
            if cost >= self.hero.hp {
                return Err(format!(
                    "{} 步损 {cost} 致命，已取消移动",
                    crate::run::coord(step)
                ));
            }
            self.hero.hp -= cost;
            loss += cost;
            t.trigger(self, &crate::run::coord(step), "step");
        }
        if loss > 0 {
            self.log(format!("沿途步损 · 生命 −{loss}"));
        }
        if talking {
            if c == 'M' && t.hooks.buy.is_none() {
                return Err("道具插件未启用".into());
            }
            if c != 'M' && t.hooks.answer.is_none() {
                return Err("剧情插件未启用".into());
            }
            return Ok(if c == 'M' {
                Event::Shop
            } else {
                Event::Talk(i)
            });
        }
        let sound = if t.book.enemies.contains_key(&c) {
            let cue = t.hooks.resolve.ok_or("战斗插件未启用")?(t, self, i)?;
            t.trigger(self, &crate::run::coord(i), "battle");
            cue
        } else if let Some(item) = t.book.items.get(&c) {
            t.grant(self, item)?;
            t.trigger(self, &crate::run::coord(i), "pickup");
            match c {
                '*' => "bell",
                'y' | 'b' | 'r' => "key",
                _ => "pick",
            }
        } else {
            match c {
                '.' => return Ok(Event::Sound("step")),
                'Y' | 'B' | 'R' => {
                    let k = "YBR".find(c).unwrap();
                    let color = ["黄", "蓝", "红"][k];
                    if self.hero.keys[k] < 1 {
                        return Err(format!("缺少{color}钥匙"));
                    }
                    self.hero.keys[k] -= 1;
                    self.log(format!("打开{color}门 · {color}钥匙 −1"));
                    "door"
                }
                '/' => {
                    if self.hero.pick < 1 {
                        return Err("有裂纹，需要破墙镐".into());
                    }
                    self.hero.pick -= 1;
                    self.log("暗道打开了 · 破墙镐 −1");
                    "door"
                }
                'X' => return Err(format!("银闸紧闭 · 寻找「{}」拉杆", level.link)),
                'x' => {
                    let mut opened = vec![];
                    for (j, room) in t
                        .floors
                        .iter()
                        .enumerate()
                        .filter(|(_, r)| r.link == level.link)
                    {
                        if room.find('X').is_some() {
                            for tile in &mut self.grids[j] {
                                if *tile == 'X' {
                                    *tile = '.'
                                }
                            }
                            opened.push(format!("{}F", j + 1));
                        }
                    }
                    self.log(format!(
                        "「{}」接通 · {} 银闸已开",
                        level.link,
                        opened.join("、")
                    ));
                    "bell"
                }
                '^' => {
                    let loss = 30 * (level.zone as i32 + 1);
                    if self.hero.hp <= loss {
                        return Err("生命不足以通过地刺".into());
                    }
                    self.hero.hp -= loss;
                    self.log(format!("踩到地刺 · 生命 −{loss}"));
                    return Ok(Event::Sound("hit"));
                }
                '~' => {
                    self.pos = (0..CELLS)
                        .find(|&j| i != j && self.grid()[j] == '~')
                        .ok_or("法阵未连接")?;
                    self.log("穿过了镜面法阵");
                    return Ok(Event::Sound("stairs"));
                }
                '<' | '>' => {
                    self.jump(t, if c == '<' { f - 1 } else { f + 1 }, c == '<');
                    return Ok(Event::Sound("stairs"));
                }
                _ => return Err("无路可走".into()),
            }
        };
        self.grids[f][i] = '.';
        Ok(Event::Sound(sound))
    }

    pub fn answer(&mut self, t: &Tower, i: usize, n: usize) -> Result<(), String> {
        let room = &t.floors[self.floor];
        if self.grid()[i] == 'P' {
            self.won = true;
            self.log(t.book.finale.log.clone());
            return Ok(());
        }
        if !room.gifts.is_empty() {
            let k = room.gifts.get(n).ok_or("请选择一份礼物")?;
            t.grant(self, &t.book.items[k])?;
        } else {
            self.log("魔女在月光里打了个响指。")
        }
        self.grids[self.floor][i] = '.';
        Ok(())
    }
}

pub fn common(t: &Tower, r: &mut Run, at: &str, when: &str) {
    let Some(id) = t.floors[r.floor].events.get(at) else {
        return;
    };
    let event = &t.project.db.events[id];
    if event.when != when {
        return;
    }
    if event.once && !r.seen.insert(format!("{}:{at}:{id}", r.floor)) {
        return;
    }
    let mut line = event.text.clone();
    if !event.effect.is_empty() {
        line.push_str(" · ");
        line.push_str(&r.hero.give(&event.effect, event.amount));
    }
    if !event.cue.is_empty() {
        r.sound.clone_from(&event.cue);
    }
    r.log(line);
}
