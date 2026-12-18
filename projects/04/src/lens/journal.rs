//! Labels use the pre-turn snapshot: in particular a purchase may change ownership.
use super::*;

pub fn command(w: &World, s: &State, a: Action) -> String {
    use Action::*;
    let name = |i: Id| clipped(&w.specs[i].name, 5);
    let dest = |at| w.grid.name(w.cell(at));
    let line = match a {
        Walk(p) => format!("走到 {}", dest(p)),
        Wait => "等待一回合".into(),
        Cross(i) => w.specs[i].exit.map_or_else(
            || format!("通过{}", name(i)),
            |p| format!("换层至 {}", address(w, p)),
        ),
        Take(i) if w.specs[i].coins > 0 => format!("收取{} +{}金", name(i), w.specs[i].coins),
        Take(i) if sale(w, s, i) => format!("擅拿{}·目击报警", name(i)),
        Take(i) => format!("拾取{} 重{}", name(i), w.specs[i].mass),
        Buy(i) => format!("购买{} -{}金", name(i), w.specs[i].price),
        Drop(i, p) => format!("放下{} 至{}", name(i), dest(p)),
        Throw(i, p) => format!(
            "{}{} 至{}",
            if w.specs[i].fragile {
                "投碎"
            } else {
                "投掷"
            },
            name(i),
            dest(p)
        ),
        Push(i, p) => format!("推{} 至{}", name(i), dest(p)),
        Unlock(i) => format!("开{}·保留钥匙", name(i)),
        Strike(i) => format!("击倒{} -{}血", name(i), w.specs[i].damage),
        Break(i) if tool(w, s) => format!("用工具破{}·无伤", name(i)),
        Break(i) => format!("砸破{} -{}血", name(i), w.specs[i].brittle),
    };
    clipped(&line, 14)
}

fn place(w: &World, p: Place) -> String {
    match p {
        Place::Tile(at) => address(w, at),
        Place::Held(i) if i == w.player => "邮包".into(),
        Place::Held(i) => format!("{}手中", clipped(&w.specs[i].name, 4)),
        Place::Gone => "场外".into(),
    }
}

/// One rendered line per event, with one-based references to its actual parent,
/// not the previous row. A single offense may have several independent witnesses.
pub fn explain(w: &World, s: &State, events: &[Event]) -> Vec<String> {
    use Fact::*;
    let who = |i: Id| {
        if i == w.player {
            "你".to_owned()
        } else {
            clipped(&w.specs[i].name, 7)
        }
    };
    let mut hp = s.hp;
    let mut gold = s.gold;
    events
        .iter()
        .enumerate()
        .map(|(index, e)| {
            let cause = e.cause.and_then(|i| events.get(i)).map(|e| e.fact);
            let line = match e.fact {
                Intent(a) => format!("行动：{}", command(w, s, a)),
                Moved(i, _, Place::Gone) if w.specs[i].coins > 0 => format!("{}已换成金币", who(i)),
                Moved(i, _, Place::Gone) => format!("{}离开邮包", who(i)),
                Moved(i, from, to) => format!("{}：{}→{}", who(i), place(w, from), place(w, to)),
                Spent(cost) => {
                    gold -= cost;
                    format!("金币 {:+}，余额{gold}", -cost)
                }
                Hurt(n) => {
                    hp -= n;
                    format!("损失{n}生命，还剩{hp}")
                }
                Opened(i) if w.specs[i].brittle > 0 => format!("{}不再挡路", who(i)),
                Opened(i) => format!("{}开启", who(i)),
                Broken(i) => format!("{}碎裂", who(i)),
                Fell(i) => format!("{}倒地，可搬走", who(i)),
                Pressure(i, n) => {
                    let need = w.specs[i].pressure;
                    format!(
                        "{}称重{n}/{need}，{}",
                        who(i),
                        if n >= need { "达标" } else { "不足" }
                    )
                }
                Pulse(n) if matches!(cause, Some(Pressure(..))) => {
                    format!("秤台锁定，发出{n}号信号")
                }
                Pulse(n) => format!("条件满足，发出{n}号信号"),
                Noise(at, r) => format!("{}传出响声，范围{r}格", address(w, at)),
                Offense(at) => {
                    let what = match cause {
                        Some(Intent(Action::Strike(_))) => "击倒",
                        Some(Intent(Action::Break(_))) => "破坏",
                        Some(Moved(..)) => "擅拿",
                        _ => "违规",
                    };
                    format!("{}发生{what}，检查目击", address(w, at))
                }
                Witness(i) => format!("{}目击了违规行为", who(i)),
                Alarm => "警铃响了，本局留下警报记录".into(),
                Heard(i, at) => format!(
                    "{}听到{}的响动{}",
                    who(i),
                    address(w, at),
                    if w.specs[i].patrol {
                        "，去调查"
                    } else {
                        ""
                    }
                ),
                Tick => format!("第{}回合，结算巡逻", s.turn.saturating_add(1)),
            };
            let id = index + 1;
            let prefix = match e.cause {
                None => format!("{id}. "),
                Some(parent) => format!("{id}←{} ", parent + 1),
            };
            clipped(&format!("{prefix}{line}"), 31)
        })
        .collect()
}
