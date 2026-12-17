//! One ordered transaction: validate -> walk and resolve -> publish facts -> commit.
//! Even if the final interaction fails, no intermediate movement or reward leaks.
use crate::{rules::*, world::*};
pub struct Outcome<S> {
    pub state: Snapshot<S>,
    pub trace: Vec<Trace>,
    pub cue: &'static str,
}
impl<S: State> Rules<S> {
    pub fn start(&self, p: &Project) -> Result<Outcome<S>, String> {
        let mut state = Snapshot {
            run: Run::new(p),
            local: S::default(),
        };
        let mut trace = vec![];
        self.emit(p, &mut state, Fact::Enter { first: true }, &mut trace)?;
        Ok(Outcome {
            state,
            trace,
            cue: "ok",
        })
    }
    pub fn turn(
        &self,
        p: &Project,
        old: &Snapshot<S>,
        action: &Action,
    ) -> Result<Outcome<S>, String> {
        self.guard(p, old, action)?;
        let mut out = Outcome {
            state: old.clone(),
            trace: vec![],
            cue: "ok",
        };
        let s = &mut out.state;
        let r = &mut s.run;
        let t = &mut out.trace;
        if r.end.is_some() {
            return Err("本路线已结束，可回到之前的节点".into());
        }
        if let Some(scene) = r.scene.clone() {
            let options = &p.scenes[&scene].choices;
            let fact = match *action {
                Action::Choose(option) if option < options.len() => Fact::Choice { scene, option },
                Action::Continue if options.is_empty() => Fact::Closed,
                _ => return Err("请先完成对话选择".into()),
            };
            r.scene = None;
            self.emit(p, s, fact, t)?;
            out.cue = "choice";
        } else if r.shop {
            match *action {
                Action::Buy(i) => {
                    let msg = self.shop.ok_or("未装配商店")?(&mut r.hero, i)?;
                    r.log(msg);
                    out.cue = "pick";
                    self.emit(p, s, Fact::Bought(i), t)?
                }
                Action::Leave => {
                    r.shop = false;
                    self.emit(p, s, Fact::Closed, t)?
                }
                _ => return Err("请先离开商店".into()),
            }
        } else {
            match *action {
                Action::Use(i) => {
                    let msg = self.use_item.ok_or("未装配背包")?(&mut r.hero, i)?;
                    r.log(msg);
                    out.cue = "equip";
                    self.emit(p, s, Fact::Used(i), t)?
                }
                Action::Fly(floor) => {
                    if !r.hero.can_fly()
                        || floor == r.floor
                        || !r.rooms.get(floor).is_some_and(|m| m.visited)
                    {
                        return Err("只能飞到曾到达的其他地图".into());
                    }
                    out.cue = "travel";
                    self.travel(
                        p,
                        s,
                        Exit {
                            floor,
                            at: p.maps[floor].start,
                        },
                        t,
                    )?;
                }
                Action::Go(i) => {
                    let mut path = r.path(p, i).ok_or("无法直达，先处理沿途目标")?;
                    if path.is_empty() {
                        if !p.maps[r.floor].exits.contains_key(&i) {
                            return Err("已在这里".into());
                        }
                        path.push(i)
                    }
                    let origin = r.floor;
                    for next in path {
                        out.cue = self.step(p, s, next, t)?;
                        let r = &s.run;
                        // An interaction may relocate the actor or pause for a decision. Never run a stale path.
                        if r.scene.is_some()
                            || r.shop
                            || r.end.is_some()
                            || r.floor != origin
                            || r.pos != next
                        {
                            break;
                        }
                    }
                }
                _ => return Err("此时不能执行该操作".into()),
            }
        }
        if out.state.run.end.is_some() {
            out.cue = "win"
        }
        Ok(out)
    }
    fn travel(
        &self,
        p: &Project,
        s: &mut Snapshot<S>,
        dest: Exit,
        t: &mut Vec<Trace>,
    ) -> Result<(), String> {
        let r = &mut s.run;
        if !matches!(r.rooms[dest.floor].tile(dest.at), 0 | 2 | 10..=12 | 46) {
            return Err("落点被占用".into());
        }
        r.floor = dest.floor;
        r.pos = dest.at;
        let first = !r.room().visited;
        r.rooms[dest.floor].visited = true;
        r.log(format!("抵达 {}", p.maps[r.floor].name));
        self.emit(p, s, Fact::Enter { first }, t)
    }
    fn step(
        &self,
        p: &Project,
        s: &mut Snapshot<S>,
        at: usize,
        t: &mut Vec<Trace>,
    ) -> Result<&'static str, String> {
        let r = &mut s.run;
        let f = r.floor;
        let m = &p.maps[f];
        let from = r.pos;
        let tile = r.room().tile(at);
        let mut cue = "step";
        let mut fact = None;
        match tile {
            0 | 2 | 8 | 46 => {}
            4 => {
                if r.hero.hp <= 12 {
                    return Err("经过将耗尽生命".into());
                }
                r.hero.hp -= 12;
                r.log("地形伤害 −12");
                cue = "hit";
            }
            6 | 16 | 17 => {
                if tile == 6 {
                    r.hero.dig()?;
                    r.log("破开裂墙")
                } else {
                    let key = &mut r.hero.keys[(tile - 16) as usize];
                    if *key < 1 {
                        return Err(if tile == 16 {
                            "缺黄钥匙"
                        } else {
                            "缺蓝钥匙"
                        }
                        .into());
                    }
                    *key -= 1;
                    r.log(format!("打开{}", p.label(tile)));
                }
                cue = "door";
                fact = Some(Fact::Opened { tile, at })
            }
            7 => {
                let (x, y) = m.grid.xy(at);
                let (a, b) = m.grid.xy(from);
                let to = m
                    .grid
                    .index((2 * x).wrapping_sub(a), (2 * y).wrapping_sub(b))
                    .ok_or("推不动")?;
                if !matches!(r.room().tile(to), 0 | 2 | 8)
                    || to == m.start
                    || m.initial.tile(to) == 47
                {
                    return Err("换个方向再推".into());
                }
                r.rooms[f].objects[to] = 7;
                cue = "switch";
                fact = Some(Fact::Pushed { to });
            }
            10..=12 => {
                r.steps += usize::from(at != from);
                self.travel(p, s, *m.exits.get(&at).ok_or("没有链接")?, t)?;
                return Ok("travel");
            }
            9 | 13 | 14 | 44 | 47 => {
                if tile == 14 {
                    self.shop.ok_or("未装配商店")?;
                    r.shop = true;
                }
                self.emit(p, s, Fact::Interact { tile, at }, t)?;
                return Ok(if tile == 9 || tile == 44 {
                    "switch"
                } else {
                    "ok"
                });
            }
            18..=31 => {
                let msg = self.item.ok_or("未装配物品")?(&mut r.hero, tile)?;
                r.log(msg);
                cue = "pick";
                fact = Some(Fact::Picked { tile, at })
            }
            32..=43 => {
                let msg = self.battle.ok_or("未装配战斗")?(
                    &mut r.hero,
                    p.enemy(tile).ok_or("没有该怪物")?,
                )?;
                r.fights += 1;
                r.log(msg);
                cue = "hit";
                fact = Some(Fact::Defeated { tile, at });
            }
            45 => return Err("屏障尚未解除".into()),
            _ => return Err("不能通行".into()),
        }
        r.steps += 1;
        r.pos = at;
        r.rooms[f].objects[at] = 0;
        if let Some(event) = fact {
            self.emit(p, s, event, t)?;
        }
        if s.run.pos == at && s.run.floor == f {
            self.emit(p, s, Fact::Moved { from, to: at }, t)?
        }
        Ok(cue)
    }
}
