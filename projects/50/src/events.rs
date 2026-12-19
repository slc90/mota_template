//! Resumable interpreter for the tower's declarative event lists. The handful of
//! custom functions are implemented in Rust; no supplied code is executed.
use std::{fmt::Display, sync::Arc};

use serde_json::Value;

use crate::{
    combat, expr,
    model::{Data, Prompt, State, delta},
    movement,
};

mod scene;
mod special;
pub(crate) use scene::Scene;
#[cfg(test)]
mod tests;

// A snapshot needs only the instruction pointers, not a deep copy of the
// remaining plot. Paths are JSON pointers into the same immutable action list.
#[derive(Clone, Debug, PartialEq)]
struct Command {
    root: Arc<Value>,
    path: String,
    f: usize,
    x: i32,
    y: i32,
}

impl Command {
    fn value(&self) -> &Value {
        self.root.pointer(&self.path).unwrap_or(&Value::Null)
    }

    fn sub(&self, path: impl Display) -> Self {
        Self {
            root: self.root.clone(),
            path: format!("{}/{path}", self.path),
            f: self.f,
            x: self.x,
            y: self.y,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Step {
    Action(Command),
    Repeat(Command),
    Return,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Script {
    stack: Vec<Step>,
    choices: Vec<Command>,
    pub(crate) scene: Scene,
}

impl Script {
    pub(crate) fn idle(&self) -> bool {
        self.stack.is_empty() && self.choices.is_empty()
    }

    fn prepend(&mut self, cmd: Command) {
        match cmd.value() {
            Value::Array(list) => self
                .stack
                .extend((0..list.len()).rev().map(|i| Step::Action(cmd.sub(i)))),
            Value::Null => (),
            _ => self.stack.push(Step::Action(cmd)),
        }
    }

    fn leave(&mut self) {
        while let Some(Step::Action(_)) = self.stack.pop() {}
    }
}

pub fn push(s: &mut State, actions: &Value, x: i32, y: i32) {
    if actions.is_null() || actions.as_array().is_some_and(Vec::is_empty) {
        return;
    }
    s.script.prepend(Command {
        root: Arc::new(actions.clone()),
        path: String::new(),
        f: s.f,
        x,
        y,
    });
}

pub fn common(s: &mut State, d: &Data, name: &str, args: Vec<Value>, x: i32, y: i32) {
    let Some(actions) = d.common.get(name) else {
        return;
    };
    s.set_flag("arg0", name);
    for (i, arg) in args.into_iter().enumerate() {
        if !arg.is_null() {
            s.set_flag(&format!("arg{}", i + 1), arg);
        }
    }
    s.script.stack.push(Step::Return);
    push(s, actions, x, y);
}

pub fn choose(s: &mut State, d: &Data, index: usize) {
    let Some(prompt) = &s.prompt else { return };
    if index >= prompt.choices.len().max(1) {
        return;
    }
    if !prompt.choices.is_empty() {
        let Some(action) = s.script.choices.get(index).cloned() else {
            return;
        };
        s.script.prepend(action);
    }
    s.script.choices.clear();
    s.prompt = None;
    run(s, d);
}

pub fn run(s: &mut State, d: &Data) {
    // A malformed no-input loop must not stall the game thread.
    for _ in 0..4096 {
        if s.end.is_some() {
            s.script.stack.clear();
            s.script.choices.clear();
            return;
        }
        if s.prompt.is_some() {
            return;
        }
        match s.script.stack.pop() {
            Some(Step::Action(cmd)) => execute(s, d, &cmd, false),
            Some(Step::Repeat(cmd)) => execute(s, d, &cmd, true),
            Some(Step::Return) => (),
            None => {
                if !auto_event(s, d) {
                    return;
                }
            }
        }
    }
    s.script = Script::default();
    s.tip = "事件执行次数超限".into();
}

// All six mechanisms in this tower are one-shot, current-floor events. Mark
// the event before queuing it, including those that pause for a dialogue.
fn auto_event(s: &mut State, d: &Data) -> bool {
    let Some(locations) = d.floors[s.f]["autoEvent"].as_object() else {
        return false;
    };
    for (loc, entries) in locations {
        let Some((x, y)) = loc.split_once(',') else {
            continue;
        };
        let (Ok(x), Ok(y)) = (x.parse(), y.parse()) else {
            continue;
        };
        let Some(entries) = entries.as_object() else {
            continue;
        };
        for (index, ev) in entries {
            let Some(condition) = ev["condition"].as_str() else {
                continue;
            };
            let key = format!("@auto@{}@{loc}@{index}", s.f);
            if !s.has(&key) && expr::truth(&expr::eval(s, d, x, y, condition)) {
                s.set_flag(&key, true);
                push(s, &ev["data"], x, y);
                return true;
            }
        }
    }
    false
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or_default()
}
fn num(v: &Value) -> i64 {
    v.as_i64().unwrap_or_default()
}
fn list(v: &Value) -> &[Value] {
    v.as_array().map(Vec::as_slice).unwrap_or_default()
}

fn execute(s: &mut State, d: &Data, cmd: &Command, repeat: bool) {
    let a = cmd.value();
    let (x, y) = (cmd.x, cmd.y);
    let eval = |v: &Value| expr::eval(s, d, x, y, text(v));
    let render = |v: &Value| expr::text(s, d, x, y, text(v));
    let kind = text(&a["type"]);
    match kind {
        "" if a.is_string() => {
            s.prompt = Some(Prompt {
                text: render(a),
                choices: vec![],
            })
        }
        "" if a["data"].is_array() => s.script.prepend(cmd.sub("data")),
        "tip" => s.tip = render(&a["text"]),
        "choices" => {
            let mut prompt = Prompt {
                text: render(&a["text"]),
                choices: vec![],
            };
            let mut branches = vec![];
            for (i, option) in list(&a["choices"]).iter().enumerate() {
                if !option["condition"].is_null() && !expr::truth(&eval(&option["condition"])) {
                    continue;
                }
                prompt.choices.push(render(&option["text"]));
                branches.push(cmd.sub(format_args!("choices/{i}/action")));
            }
            s.script.choices = branches;
            s.prompt = Some(prompt);
        }
        "if" => {
            let take = expr::truth(&eval(&a["condition"]));
            s.script.prepend(cmd.sub(take));
        }
        "switch" => {
            let key = eval(&a["condition"]);
            if let Some(i) = list(&a["caseList"])
                .iter()
                .position(|c| c["case"] == "default" || eval(&c["case"]) == key)
            {
                s.script
                    .prepend(cmd.sub(format_args!("caseList/{i}/action")));
            }
        }
        "while" | "for" => {
            if kind == "for" {
                let key = expr::key(s, x, y, text(&a["name"]));
                let step = num(&eval(&a["step"]));
                let next = if repeat {
                    num(s.flag(&key)).saturating_add(step)
                } else {
                    num(&eval(&a["from"]))
                };
                let end = num(&eval(&a["to"]));
                if step == 0 || (step > 0 && next > end) || (step < 0 && next < end) {
                    s.set_flag(&key, Value::Null);
                    return;
                }
                s.set_flag(&key, next);
            } else if !expr::truth(&eval(&a["condition"])) {
                return;
            }
            s.script.stack.push(Step::Repeat(cmd.clone()));
            s.script.prepend(cmd.sub("data"));
        }
        "break" => s.script.leave(),
        "exit" => s.script.stack.clear(),
        "insert" => {
            let name = text(&a["name"]);
            // Every page of the notebook eventually exits the entire script;
            // replace its previous page rather than accumulating recursive calls.
            if name == "记事本" {
                s.script.stack.clear();
            }
            common(s, d, name, list(&a["args"]).to_vec(), x, y);
        }
        "setValue" | "setEnemy" => {
            if s.f == 3 && a["name"] == "status:hp" {
                scene::save_hero(s, 0);
            }
            assign(s, d, a, x, y);
        }
        "function" => special::invoke(s, d, text(&a["function"]), x, y),
        "playSound" => {
            s.cue = d.audio(text(&a["name"])).into();
            s.script.scene.sound(&s.cue);
        }
        "playBgm" => {
            s.music = d.audio(text(&a["name"])).into();
            s.set_flag(
                "__bgm__",
                if a["keep"] == true {
                    a["name"].clone()
                } else {
                    Value::Null
                },
            );
        }
        "sleep" => s.script.scene.sleep(num(&a["time"]) as u32),
        "waitAsync" => s.script.scene.wait(),
        "setCurtain" => scene::curtain(s, a),
        "changeFloor" => {
            let ms = num(&a["time"]) as u32;
            scene::save_hero(s, ms / 2);
            s.script.scene.sleep(ms);
            movement::change_floor(s, d, a);
        }
        "moveHero" => {
            // The two one-way flowers force a step onto an otherwise blocked tile.
            for step in list(&a["steps"]) {
                let (dir, count) = stride(step);
                let (dx, dy) = delta(dir);
                s.dir = dir.to_owned();
                s.x += dx * count;
                s.y += dy * count;
            }
        }
        "battle" if a["id"].is_string() => {
            scene::strike(s, (x, y), false);
            combat::fight(s, d, text(&a["id"]), -1, -1, true);
        }
        "hide" | "show" | "setBlock" | "setBgFgBlock" | "move" | "generateMove" | "openDoor"
        | "closeDoor" | "battle" => {
            let f = text(&a["floorId"])
                .strip_prefix("MT")
                .and_then(|f| f.parse().ok())
                .unwrap_or(cmd.f);
            if f >= d.floors.len() {
                return;
            }
            let loc = &a["loc"];
            let locations = if loc[0].is_array() {
                list(loc)
            } else {
                std::slice::from_ref(loc)
            };
            let start = s.script.scene.now();
            for pos in locations {
                let coord = |v: &Value, default| match v {
                    Value::String(code) => num(&expr::eval(s, d, x, y, code)) as i32,
                    _ => v.as_i64().map_or(default, |n| n as i32),
                };
                let pos = (coord(&pos[0], x), coord(&pos[1], y));
                tile_action(s, d, a, f, pos, start);
            }
        }
        "win" => {
            s.end = Some(render(&a["reason"]));
            s.music = d.audio("游戏胜利").into();
        }
        "setText" | "comment" | "update" => (),
        _ => (),
    }
}

fn assign(s: &mut State, d: &Data, a: &Value, x: i32, y: i32) {
    let name = text(&a["name"]);
    let id = text(&a["id"]);
    let mut v = expr::eval(s, d, x, y, text(&a["value"]));
    if let Some(op) = a["operator"].as_str() {
        let lhs = if id.is_empty() {
            num(&expr::eval(s, d, x, y, name))
        } else {
            num(&s.enemy(d, id)[name])
        };
        v = match op {
            "+=" => lhs.saturating_add(num(&v)).into(),
            "-=" => lhs.saturating_sub(num(&v)).into(),
            "/=" => lhs.checked_div(num(&v)).unwrap_or(lhs).into(),
            _ => v,
        };
    }
    if !id.is_empty() {
        let mut enemy = s.enemy(d, id).clone();
        enemy[name] = v;
        s.enemies.insert(id.to_owned(), enemy);
        return;
    }
    match name {
        "status:hp" => s.hp = num(&v),
        "status:atk" => s.atk = num(&v),
        "status:def" => s.def = num(&v),
        "status:money" => s.money = num(&v),
        _ if name.starts_with("item:") => {
            let id = &name[5..];
            let count = num(&v) - s.item(id);
            if count > 0 {
                // Rewards use the same effect and tip as pickups, but do not
                // consume any map block. Only keys are awarded in bundles.
                combat::take(s, d, id, -1, -1);
                if count > 1 {
                    s.give(id, count - 1);
                }
            } else {
                s.give(id, count);
            }
        }
        _ => s.set_flag(&expr::key(s, x, y, name), v),
    }
}

fn remove(s: &mut State, f: usize, x: i32, y: i32) {
    if matches!(s.raw_tile(f, x, y), 121 | 122) {
        s.set_flag("对话能量", 2);
    }
    s.set_tile(f, x, y, 0);
    s.disable(f, x, y, true);
}

fn stride(step: &Value) -> (&str, i32) {
    let (dir, count) = text(step).split_once(':').unwrap_or((text(step), "1"));
    (dir, count.parse().unwrap_or(1))
}

fn tile_action(s: &mut State, d: &Data, a: &Value, f: usize, (x, y): (i32, i32), start: u32) {
    let kind = text(&a["type"]);
    let n = match text(&a["name"]) {
        "bg" => s.bg(f, x, y),
        "fg" => s.fg(f, x, y),
        _ => s.tile(f, x, y),
    };
    let id = text(&a["id"]);
    if a["destruct"] == true {
        s.detach(f, x, y);
    }
    match kind {
        "show" => s.disable(f, x, y, false),
        "hide" if a["remove"] == true => remove(s, f, x, y),
        "hide" => s.disable(f, x, y, true),
        "setBlock" | "setBgFgBlock" => {
            let number = text(&a["number"]);
            let tile = number.parse().unwrap_or_else(|_| d.num(number));
            match text(&a["name"]) {
                "bg" => s.set_bg(f, x, y, tile),
                "fg" => s.set_fg(f, x, y, tile),
                _ => s.set_tile(f, x, y, tile),
            }
        }
        "move" | "generateMove" => {
            let tile = if kind == "move" {
                if n == 0 {
                    return;
                }
                remove(s, f, x, y);
                n
            } else {
                d.num(id)
            };
            let (tx, ty) = scene::travel(s, a, (x, y), tile);
            if a["keep"] == true {
                s.set_tile(f, tx, ty, tile);
            }
            return;
        }
        "openDoor" => {
            if a["needKey"] == true
                && let Some(keys) = d.maps[n.to_string()]["doorInfo"]["keys"].as_object()
            {
                if keys.iter().any(|(k, v)| s.item(k) < num(v)) {
                    return;
                }
                for (k, v) in keys {
                    s.give(k, -num(v));
                }
            }
            s.set_tile(f, x, y, 0);
            s.cue = d.audio("开关门").into();
            push(s, &d.floors[f]["afterOpenDoor"][format!("{x},{y}")], x, y);
        }
        "closeDoor" => {
            s.set_tile(f, x, y, d.num(id));
            s.cue = d.audio("开关门").into();
        }
        "battle" if n != 0 => {
            scene::strike(s, (x, y), true);
            combat::fight(s, d, d.id(n), x, y, true);
            return;
        }
        _ => (),
    }
    if f == s.f {
        scene::tile(s, d, a, start, (x, y), n);
    }
}
