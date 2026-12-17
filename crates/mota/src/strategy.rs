//! Player-side projections only. Never export a Run, private state, trace or raw rule error.
use crate::{
    battle::{Report, forecast},
    rules::{Rules, Snapshot, State},
    world::{Action, Project, Run},
};
use serde_json::{Value, json};

// Same byte order as loading::ALPHABET (private to the loader).
const SYMBOLS: &[u8] = b".#,:^~/O_o@><NM*YBybpadsrqf12345ABCDEFGHIJKL?X+!";

fn seen(r: &Run, f: usize) -> bool {
    r.rooms.get(f).is_some_and(|room| room.visited)
}

fn choices(p: &Project, r: &Run) -> usize {
    r.scene
        .as_ref()
        .and_then(|k| p.scenes.get(k))
        .map_or(0, |s| s.choices.len())
}

fn enemy(p: &Project, r: &Run, id: u8) -> Option<Report> {
    if !(32..=43).contains(&id) {
        return None;
    }
    Some(forecast(&r.hero, p.enemy(id)?))
}

fn metrics(b: &Report) -> Value {
    json!({"safe":b.safe,"loss":b.loss,"rounds":b.rounds,"need":b.need,
        "critical":b.critical,"saving":b.saving,"benefit":b.benefit})
}

fn obstacle(r: &Run, id: u8, b: Option<&Report>) -> Option<&'static str> {
    match id {
        4 if r.hero.hp <= 12 => Some("terrain_lethal"),
        6 if r.hero.picks < 1 => Some("pick"),
        16 if r.hero.keys[0] < 1 => Some("yellow_key"),
        17 if r.hero.keys[1] < 1 => Some("blue_key"),
        32..=43 if b.is_none() => Some("unknown_enemy"),
        32..=43 if b.is_some_and(|v| v.loss.is_none()) => Some("armor"),
        32..=43 if b.is_some_and(|v| !v.safe) => Some("lethal"),
        45 => Some("barrier"),
        _ => None,
    }
}

pub fn observe(p: &Project, r: &Run, compact: bool) -> Value {
    if !seen(r, r.floor) {
        return json!({"stop":"unseen"});
    }
    let map = &p.maps[r.floor];
    let g = map.grid;
    let h = &r.hero;
    let (atk, def) = h.power();
    let (matk, mdef) = h.magic();
    let mut out = json!({"floor":r.floor+1,"at":g.name(r.pos),"hp":h.hp,"atk":atk,
        "def":def,"matk":matk,"mdef":mdef,"gold":h.gold,"keys":h.keys,"level":h.level,
        "xp":h.xp,"energy":h.energy,"shop":r.shop,"dialog":r.scene.is_some(),
        "choices":choices(p,r),"ended":r.end.is_some(),"steps":r.steps,"fights":r.fights});
    if compact {
        return out;
    }
    let room = r.room();
    let mut prev = vec![0; g.area()];
    g.routes(r.pos, &mut prev, |i| room.access(i));
    let mut rows = vec![String::new(); g.1];
    let mut targets = vec![];
    for (i, &from) in prev.iter().enumerate() {
        let id = room.tile(i);
        let symbol = SYMBOLS.get(id as usize).copied().unwrap_or(b'?') as char;
        rows[i / g.0].push(if i == r.pos { '*' } else { symbol });
        if matches!(id, 0..=3 | 5 | 46) {
            continue;
        }
        let battle = enemy(p, r, id);
        let direct = from < g.area() && (i != r.pos || map.exits.contains_key(&i));
        let reason = if !direct {
            Some("path")
        } else if r.end.is_some() {
            Some("ended")
        } else if r.scene.is_some() {
            Some("dialog")
        } else if r.shop {
            Some("shop")
        } else if id == 7 {
            let (x, y) = g.xy(i);
            let (a, b) = g.xy(from);
            let ok = g
                .index((2 * x).wrapping_sub(a), (2 * y).wrapping_sub(b))
                .is_some_and(|k| matches!(room.tile(k), 0 | 2 | 8) && k != map.start);
            (!ok).then_some("push")
        } else {
            obstacle(r, id, battle.as_ref())
        };
        let mut target = json!({"at":g.name(i),"id":id,"direct":direct,"blocked":reason});
        if let Some(b) = battle {
            target["battle"] = metrics(&b);
        }
        if id == 4 {
            target["loss"] = json!(12);
        }
        targets.push(target);
    }
    out["name"] = json!(map.name);
    out["rows"] = json!(rows);
    out["targets"] = json!(targets);
    out["hero"] = json!(h);
    out["visited"] = json!(
        r.rooms
            .iter()
            .enumerate()
            .filter(|(_, m)| m.visited)
            .map(|(i, _)| i + 1)
            .collect::<Vec<_>>()
    );
    out
}

pub fn diff(a: &Run, b: &Run) -> Value {
    let (x, y) = (&a.hero, &b.hero);
    let d = |l: i32, r: i32| i64::from(r) - i64::from(l);
    let (ax, dx) = x.power();
    let (ay, dy) = y.power();
    let (mx, sx) = x.magic();
    let (my, sy) = y.magic();
    let mut rooms = vec![];
    for (i, (l, r)) in a.rooms.iter().zip(&b.rooms).enumerate() {
        if l.visited != r.visited {
            rooms.push(json!({"floor":i+1,"visited":r.visited}));
        } else if l.visited {
            let n = l.objects.len().min(r.objects.len());
            let changed = (0..n)
                .filter(|&k| l.tile(k) != r.tile(k))
                .collect::<Vec<_>>();
            if !changed.is_empty() {
                rooms.push(json!({"floor":i+1,"cells":changed}));
            }
        }
    }
    let mut delta = json!({"from":[a.floor+1,a.pos],"to":[b.floor+1,b.pos],"rooms":rooms,
        "hp":d(x.hp,y.hp),"net_hp_loss":d(y.hp,x.hp),"battle_loss":null,
        "atk":d(ax,ay),"def":d(dx,dy),"matk":d(mx,my),"mdef":d(sx,sy),
        "base":[d(x.atk,y.atk),d(x.def,y.def),d(x.matk,y.matk),d(x.mdef,y.mdef)],
        "keys":[d(x.keys[0],y.keys[0]),d(x.keys[1],y.keys[1])],"gold":d(x.gold,y.gold),
        "xp":d(x.xp,y.xp),"level":d(x.level,y.level),"energy":d(x.energy,y.energy),
        "supplies":d(x.supplies,y.supplies),"picks":d(x.picks,y.picks),
        "steps":b.steps as i64-a.steps as i64,"fights":b.fights as i64-a.fights as i64});
    delta["flight"] = json!([x.flight, y.flight]);
    delta["equipped"] = json!([x.equipped, y.equipped]);
    delta["owned"] = json!([x.owned, y.owned]);
    delta["stance"] = json!([x.stance, y.stance]);
    delta
}

fn parse(p: &Project, r: &Run, token: &str) -> Option<Action> {
    if let Some((verb, arg)) = token.split_once(':') {
        let n = arg.parse::<usize>().ok()?.checked_sub(1)?;
        return Some(match verb {
            "buy" => Action::Buy(n),
            "use" => Action::Use(n),
            "fly" => Action::Fly(n),
            "choose" => Action::Choose(n),
            _ => return None,
        });
    }
    match token {
        "back" => Some(Action::Leave),
        "skip" => Some(Action::Continue),
        _ => p.maps[r.floor].grid.at(token).map(Action::Go),
    }
}

fn hint(b: &Report) -> &'static str {
    if b.loss.is_none() {
        "raise_attack_or_magic"
    } else if b.saving > 0 {
        "check_attack_threshold"
    } else if b.benefit > 0 {
        "check_defense"
    } else if !b.safe {
        "recover_or_avoid"
    } else if b.loss.unwrap_or(0) > 0 {
        "check_shield"
    } else {
        "no_loss"
    }
}

fn branch<S: State>(p: &Project, rules: &Rules<S>, start: &Snapshot<S>, route: &str) -> Value {
    if route.len() > 4096 {
        return json!({"stop":"byte_limit"});
    }
    let mut tokens = route.split_whitespace().peekable();
    let mut state = start.clone();
    let (mut used, mut auto) = (0usize, 0usize);
    let (mut loss, mut spent, mut gained) = (0i64, 0i64, 0i64);
    let mut low = start.run.hero.hp;
    let mut battles = vec![];
    let stop = loop {
        let r = &state.run;
        if r.end.is_some() {
            break "ended";
        }
        let next = tokens.peek().copied();
        let count = choices(p, r);
        let fast = r.scene.is_some() && count == 0 && next != Some("skip");
        let action = if fast {
            if auto >= 32 {
                break "dialog_limit";
            }
            Action::Continue
        } else {
            if count > 0 && !next.is_some_and(|s| s.starts_with("choose:")) {
                break "choice";
            }
            let Some(token) = next else {
                break "complete";
            };
            if used >= 128 {
                break "step_limit";
            }
            let Some(a) = parse(p, r, token) else {
                break "invalid";
            };
            a
        };
        let mut fallback = "rule";
        let mut battle = None;
        match action {
            Action::Choose(i) if i >= count => break "invalid_choice",
            Action::Continue if r.scene.is_none() => break "no_dialog",
            _ if r.scene.is_none()
                && r.shop
                && !matches!(action, Action::Buy(_) | Action::Leave) =>
            {
                break "shop";
            }
            Action::Buy(_) | Action::Leave if !r.shop => break "no_shop",
            Action::Buy(i) if r.hero.preview_buy(i).is_err() => fallback = "price_or_index",
            Action::Use(i) if r.hero.preview_item(i).is_err() => fallback = "inventory",
            Action::Fly(f) => {
                if !seen(&start.run, f) {
                    break "unseen";
                }
                fallback = "flight";
            }
            Action::Go(i) => {
                let id = r.room().tile(i);
                if r.path(p, i).is_none() {
                    break "path";
                }
                if matches!(id, 10..=12)
                    && p.maps[r.floor]
                        .exits
                        .get(&i)
                        .is_some_and(|e| !seen(&start.run, e.floor))
                {
                    break "unseen";
                }
                battle = enemy(p, r, id);
                if let Some(b) = &battle {
                    battles.push(json!({"step":used+1,"id":id,"estimate":metrics(b),"hint":hint(b),"resolved":false}));
                }
                fallback = obstacle(r, id, battle.as_ref()).unwrap_or(match id {
                    7 => "push",
                    _ if r.pos == i => "same_cell",
                    _ => "rule",
                });
            }
            _ => (),
        }
        let Ok(result) = rules.turn(p, &state, &action) else {
            break fallback;
        };
        let after = &result.state.run;
        if !seen(&start.run, after.floor) {
            break "unseen";
        }
        let change = i64::from(after.hero.gold) - i64::from(r.hero.gold);
        spent += (-change).max(0);
        gained += change.max(0);
        low = low.min(after.hero.hp);
        if let Some(b) = battle.filter(|_| after.fights > r.fights) {
            loss += i64::from(b.loss.unwrap_or(0));
            if let Some(entry) = battles.last_mut() {
                entry["resolved"] = json!(true);
            }
        }
        state = result.state;
        if fast {
            auto += 1;
        } else {
            tokens.next();
            used += 1;
        }
    };
    let r = &state.run;
    let mut delta = diff(&start.run, r);
    // Reactions may mark other rooms visited. Never disclose them via a simulation.
    if let Some(rooms) = delta["rooms"].as_array_mut() {
        rooms.retain(|v| v.get("visited").is_none());
    }
    json!({"stop":stop,"used":used,"auto":auto,"pending":tokens.peek().is_some(),
        "end":observe(p,r,true),"delta":delta,"min_hp":low,"estimated_loss":loss,
        "gold_in":gained,"gold_out":spent,"battles":battles})
}

pub fn compare<S: State>(
    p: &Project,
    rules: &Rules<S>,
    start: &Snapshot<S>,
    routes: &[String],
) -> Value {
    if !seen(&start.run, start.run.floor) {
        return json!({"stop":"unseen"});
    }
    let results = routes
        .iter()
        .take(16)
        .map(|s| branch(p, rules, start, s))
        .collect::<Vec<_>>();
    json!({"start":observe(p,&start.run,true),"routes":results,"omitted":routes.len().saturating_sub(16)})
}
