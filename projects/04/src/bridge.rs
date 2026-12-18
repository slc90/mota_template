//! Optional loopback BRP. No arbitrary file paths, reflection or state replacement.
use crate::{app::Host, lens, model::Page, player::Player};
use bevy::{
    prelude::*,
    remote::{BrpResult, RemoteMethods, RemotePlugin, http::RemoteHttpPlugin},
};
use mota::{
    canvas::Desktop,
    paint::{Art, H, W},
};
use serde_json::{Value, json};
mod planning;

fn catalog(_: In<Option<Value>>) -> BrpResult {
    Ok(json!({"version":1,"tools":[
        {"method":"mota/observe","name":"observe","description":"看当前楼层、背包和所有合法动作。compact 只看状态。"},
        {"method":"mota/play","name":"play","description":"和玩家共用操作。传 actions 字符串，如 scene:0 new G8 ok，或传合法动作 JSON 数组。时间机器 time seek:2 take。","params_schema":{"type":"object","required":["actions"],"properties":{"actions":{"type":"string"},"compact":{"type":"boolean"}}}},
        {"method":"mota/compare","name":"compare","description":"只读比较当前局面的候选操作。routes 数组，最多八组，每组可用字符串或合法动作数组。"},
        {"method":"mota/diff","name":"diff","description":"比较所选分支上的 from 和 to 两个回合。"}
    ]}))
}
fn status(g: &Player) -> Value {
    let m = g.m();
    let w = m.w();
    let s = g.s();
    json!({"turn":s.turn,"floor":1+w.floor(g.at()),"at":w.grid.name(w.cell(g.at())),"hp":s.hp,"gold":s.gold,"alarm":s.alarm,
        "held":s.held(w.player).map(|i|&w.specs[i].name).collect::<Vec<_>>(),"load":w.load(s,w.player),"extra":m.bonus(s),"missed":[m.missed(s,false),m.missed(s,true)],"won":m.won(s)})
}
fn report(h: &Host, compact: bool) -> Value {
    if h.desk {
        let v = &h.lab.as_ref().unwrap().view;
        let mut out = json!({"page":"Desk","scene":v.scene,"pin":v.pin,"budget":v.budget,"busy":v.busy,"counts":v.counts,"tab":v.tab,"selected":v.selected,"stats":v.stats,"reason":v.stop,"notice":v.notice});
        if !compact {
            out["rows"] = Value::Array(
                v.rows
                    .iter()
                    .map(|r| json!([r.title, r.metrics, r.tags, r.playable]))
                    .collect(),
            )
        }
        return out;
    }
    let g = &h.game;
    let mut out =
        json!({"page":format!("{:?}",g.page),"scene":g.scene,"id":g.m().id,"notice":g.notice});
    if matches!(g.page, Page::Title | Page::Help) {
        if !compact {
            out["scenes"] = json!(g.screen().names)
        }
        return out;
    }
    out["state"] = status(g);
    out["time"] = json!({"step":g.tape.step(),"total":g.tape.total(),"branch":g.tape.branch()+1,"branches":g.tape.branches(),"external":g.external});
    if compact {
        return out;
    }
    let v = g.screen();
    let w = g.m().w();
    out["mission"] = json!([v.goal, v.optional, v.hint]);
    out["selection"] = json!({"at":w.grid.name(v.selected),"detail":v.inspect,"options":v.actions});
    out["board"] = Value::Array(v.cells.iter().map(|c| json!([c.name, c.seen])).collect());
    out["legal"] = Value::Array(
        g.actions()
            .iter()
            .enumerate()
            .map(|(i, a)| json!([format!("do:{i}"), lens::command(w, g.s(), *a), a]))
            .collect(),
    );
    if let Some((log, events, _)) = g.recent() {
        out["log"] = json!(log);
        out["events"] = json!(events)
    }
    out["detail"] = json!(v.detail);
    out["ending"] = json!(v.ending);
    out
}
fn observe(In(args): In<Option<Value>>, h: Res<Host>) -> BrpResult {
    Ok(report(&h, args.unwrap_or_default()["compact"] == true))
}
// Legal structured actions can be sent directly from a search witness. Translate
// them to the same index as the ordinary action menu, not to a special simulator.
fn commands(v: &Value, max: usize) -> Result<Vec<Value>, String> {
    let list: Vec<Value> = match v {
        Value::String(s) => s
            .split_whitespace()
            .take(max + 1)
            .map(Value::from)
            .collect(),
        Value::Array(l) if l.len() <= max => l.clone(),
        _ => return Err("请传操作字符串或数组".into()),
    };
    if list.is_empty() || list.len() > max {
        return Err(format!("请传 1 至 {max} 项动作"));
    }
    Ok(list)
}
fn action(g: &Player, v: &Value) -> Result<String, String> {
    if let Some(s) = v.as_str() {
        return Ok(s.to_owned());
    }
    g.actions()
        .iter()
        .position(|a| json!(a) == *v)
        .map(|i| format!("do:{i}"))
        .ok_or("不是当前合法动作".into())
}
fn play(In(args): In<Option<Value>>, mut h: ResMut<Host>) -> BrpResult {
    let p = args.unwrap_or_default();
    let mut used = 0;
    let result = commands(&p["actions"], 512).and_then(|list| {
        for v in list {
            let cmd = action(&h.game, &v)?;
            h.send(&cmd, true)?;
            used += 1;
            if h.quitting() {
                break;
            }
        }
        Ok(())
    });
    let mut out = report(&h, p["compact"] == true);
    out["used"] = json!(used);
    out["stop"] = json!(result.err());
    Ok(out)
}
fn frame(In(args): In<Option<Value>>, h: Res<Host>, mut art: ResMut<Art>) -> BrpResult {
    h.draw(&mut art, 0);
    let n = args.unwrap_or_default()["slot"]
        .as_u64()
        .unwrap_or(0)
        .min(40);
    let _ = std::fs::create_dir_all(".work/p4");
    let ok = image::save_buffer(
        format!(".work/p4/f{n}.png"),
        &art.pixels,
        W as u32,
        H as u32,
        image::ColorType::Rgba8,
    )
    .is_ok();
    Ok(json!({"ok":ok,"slot":n,"targets":art.hits.len()}))
}
pub fn install(app: &mut App, port: u16, debug: bool) {
    let mut plugin = RemotePlugin::default()
        .with_method_main("mota/observe", observe)
        .with_method_main("mota/play", play)
        .with_method_main("mota/diff", planning::diff)
        .with_method_main("mota/compare", planning::compare)
        .with_method_main("brp_extras/agent_tools", catalog);
    if debug {
        plugin = plugin.with_method_main("mota/debug_frame", frame)
    }
    app.add_plugins(plugin);
    let all = app.world_mut().remove_resource::<RemoteMethods>().unwrap();
    let mut methods = RemoteMethods::new();
    for name in [
        "rpc.discover",
        "brp_extras/agent_tools",
        "mota/observe",
        "mota/play",
        "mota/compare",
        "mota/diff",
        "mota/debug_frame",
    ] {
        if let Some(id) = all.get(name) {
            methods.insert(name, *id);
        }
    }
    app.insert_resource(methods);
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.insert_resource(RemoteMethods::new());
    }
    app.add_plugins(
        RemoteHttpPlugin::default()
            .with_address(std::net::Ipv4Addr::LOCALHOST)
            .with_port(port),
    );
}
