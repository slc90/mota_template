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
        let distance = path.len() - 1;
        self.steps += distance as u32;
        if distance > 0 {
            self.pos = path[distance - 1];
        }
        if c == 'M' || c == 'W' || c == 'P' {
            self.steps = self.steps.saturating_sub(1);
            return Ok(if c == 'M' {
                Event::Shop
            } else {
                Event::Talk(i)
            });
        }
        self.pos = i;
        let sound = if let Some(e) = t.book.enemies.get(&c) {
            let b = e
                .forecast(&self.hero)
                .ok_or_else(|| format!("无法破防 · 攻击需要达到 {}", e.4 + 1))?;
            if !b.safe {
                return Err(format!("此战需 {} 生命，先去补给", b.loss + 1));
            }
            self.hero.hp -= b.loss;
            self.hero.gold += e.5;
            self.fights += 1;
            self.log(format!("击退{} · 生命 −{}   金币 +{}", e.0, b.loss, e.5));
            if e.6 == "首领" && !level.after.is_empty() {
                self.log(level.after.clone())
            }
            "hit"
        } else if let Some(item) = t.book.items.get(&c) {
            self.pickup(item);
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
            self.pickup(&t.book.items[k]);
        } else {
            self.log("魔女在月光里打了个响指。")
        }
        self.grids[self.floor][i] = '.';
        Ok(())
    }
}
