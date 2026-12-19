//! Repeatable, input-only walkthroughs. No teleport or hero/map editing commands.
use crate::{
    model::{Data, State},
    play::{self, Action, History},
};
use std::fmt::Write;

pub fn report(s: &State, map: bool) -> String {
    let mut out = format!(
        "MT{} ({},{}) {} HP={} ATK={} DEF={} GOLD={}\n{:?}",
        s.f, s.x, s.y, s.dir, s.hp, s.atk, s.def, s.money, s.items
    );
    if let Some(p) = &s.prompt {
        let _ = write!(out, "\n{} {:?}", p.text, p.choices);
    }
    if !s.tip.is_empty() {
        let _ = write!(out, "\n{}", s.tip);
    }
    if let Some(end) = &s.end {
        let _ = write!(out, "\nEND: {end}");
    }
    if map {
        out.push_str("\n  y    1   2   3   4   5   6   7   8   9  10  11");
        for y in 1..=11 {
            let _ = write!(out, "\n{y:3} ");
            for x in 1..=11 {
                match s.tile(s.f, x, y) {
                    _ if s.pos() == (x, y) => out.push_str("   @"),
                    0 => out.push_str("   ."),
                    1 => out.push_str(" ###"),
                    n => {
                        let _ = write!(out, "{n:4}");
                    }
                }
            }
        }
    }
    out
}

fn push(h: &mut History, d: &Data, action: Action) -> Result<(), String> {
    let after = play::advance(h.state(), d, &action)?;
    h.try_push(action, after)?;
    // Plain dialogue has exactly one input, but still record it in the replay.
    for _ in 0..256 {
        if !h
            .state()
            .prompt
            .as_ref()
            .is_some_and(|p| p.choices.is_empty())
        {
            return Ok(());
        }
        let next = Action::Choose(0);
        h.try_push(next.clone(), play::advance(h.state(), d, &next)?)?;
    }
    Err("对话未结束".into())
}

fn token(h: &mut History, d: &Data, t: &str) -> Result<(), String> {
    let s = h.state();
    if t == "?" {
        println!("{}", report(s, true));
        return Ok(());
    }
    if let Some(f) = t.strip_prefix('@') {
        if f.parse::<usize>().ok() != Some(s.f) {
            return Err(format!("预期 MT{f}，实际 MT{}", s.f));
        }
    } else if let Some(n) = t.strip_prefix('/') {
        let i = n
            .parse::<u16>()
            .ok()
            .and_then(|i| i.checked_sub(1))
            .ok_or("选项从 1 起")?;
        push(h, d, Action::Choose(i))?;
    } else if let Some(f) = t.strip_prefix("f:") {
        push(h, d, Action::Fly(f.parse().map_err(|_| "楼层编号错误")?))?;
    } else if let Some(id) = t.strip_prefix("i:") {
        push(h, d, Action::Use(id.into()))?;
    } else if let Some((x, y)) = t.split_once(',') {
        let x = x.parse().map_err(|_| "横坐标有误")?;
        let y = y.parse().map_err(|_| "纵坐标有误")?;
        let route = play::click(s, d, x, y).ok_or("没有到达该位置的安全路径")?;
        for a in route {
            push(h, d, a)?;
        }
    } else {
        for c in t.chars() {
            let a = match c {
                'l' => Action::Left,
                'r' => Action::Right,
                'u' => Action::Up,
                'd' => Action::Down,
                'z' => Action::Turn,
                _ => return Err(format!("未知指令 {c}")),
            };
            push(h, d, a)?;
        }
    }
    Ok(())
}

pub fn run(d: &Data, route: &str) -> Result<History, String> {
    let mut h = History::new(play::start(d));
    for (line, text) in route.trim_start_matches('\u{feff}').lines().enumerate() {
        let commands = text.split('#').next().unwrap_or_default();
        for (i, t) in commands.split_whitespace().enumerate() {
            if t == "!" {
                return Ok(h);
            }
            token(&mut h, d, t).map_err(|e| {
                format!(
                    "第 {} 行第 {} 项 {t}，第 {} 步：{e}\n{}",
                    line + 1,
                    i + 1,
                    h.step(),
                    report(h.state(), true)
                )
            })?;
        }
    }
    Ok(h)
}
