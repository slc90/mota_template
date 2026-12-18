use super::*;
fn delta(g: &Player, x: &mota_sim::State, y: &mota_sim::State) -> Value {
    let w = g.m().w();
    let changes: Vec<_> = x
        .bodies
        .iter()
        .zip(&y.bodies)
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .filter(|(i, _)| {
            [x, y].iter().any(|s| {
                s.bodies[*i]
                    .at()
                    .is_none_or(|p| w.floor(p) == w.floor(w.player_at(s)))
            })
        })
        .map(|(i, (a, b))| json!([i, w.specs[i].name, a, b]))
        .collect();
    json!({"turns":y.turn as i64-x.turn as i64,"hp":y.hp-x.hp,"gold":y.gold-x.gold,"alarm":[x.alarm,y.alarm],"changes":changes})
}
pub(super) fn diff(In(args): In<Option<Value>>, h: Res<Host>) -> BrpResult {
    let g = &h.game;
    if h.desk || matches!(g.page, Page::Title | Page::Help) {
        return Ok(json!({"error":"请先进入游戏"}));
    }
    let p = args.unwrap_or_default();
    let mut t = g.tape.clone();
    let a = p["from"].as_u64().unwrap_or(0) as usize;
    let b = p["to"].as_u64().unwrap_or(t.step() as u64) as usize;
    if a > t.total() || b > t.total() {
        return Ok(json!({"error":"回合超出当前分支"}));
    }
    t.seek(a);
    let before = t.state().clone();
    t.seek(b);
    Ok(delta(g, &before, t.state()))
}
fn preview(g: &Player, route: &Value) -> Value {
    let mut q = g.clone();
    q.sandbox = true;
    let mut used = 0;
    let result = commands(route, 128).and_then(|list| {
        for v in list {
            let cmd = action(&q, &v)?;
            if matches!(
                cmd.as_str(),
                "back" | "pause" | "time" | "quit" | "undo" | "log" | "book" | "help"
            ) {
                return Err("推演只支持现场动作".into());
            }
            q.send(&cmd, true)?;
            used += 1;
            if q.page != Page::Play {
                break;
            }
        }
        Ok(())
    });
    json!({"used":used,"stop":result.err(),"end":status(&q),"delta":delta(g,g.s(),q.s())})
}
pub(super) fn compare(In(args): In<Option<Value>>, h: Res<Host>) -> BrpResult {
    let g = &h.game;
    if h.desk || g.page != Page::Play {
        return Ok(json!({"error":"请先进入现场"}));
    }
    let p = args.unwrap_or_default();
    let Some(list) = p["routes"].as_array() else {
        return Ok(json!({"error":"缺少 routes 数组"}));
    };
    let results: Vec<_> = list.iter().take(8).map(|r| preview(g, r)).collect();
    Ok(json!({"start":status(g),"routes":results,"omitted":list.len().saturating_sub(8)}))
}
