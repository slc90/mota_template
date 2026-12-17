//! Loopback BRP. Fast-forward only presentation, not the state-changing turns.
use crate::{
    controls::{Files, Page, View},
    paint::*,
    rules::{Rules, State},
    shell, strategy,
    studio::Studio,
    tape::Tape,
    world::Project,
};
use bevy::{
    prelude::*,
    remote::{BrpResult, RemoteMethods, RemotePlugin, http::RemoteHttpPlugin},
};
use serde_json::{Value, json};
const TOOLS: &str = "brp_extras/agent_tools";
const OBS: &str = "mota/observe";
const PLAY: &str = "mota/play";
const PLAN: &str = "mota/compare";
const DIFF: &str = "mota/diff";
fn catalog(_: In<Option<Value>>) -> BrpResult {
    Ok(json!({"version":1,"tools":[
     {"method":OBS,"name":"observe","description":"当前可见状态。compact 只返回数值。"},
     {"method":PLAY,"name":"play","description":"同玩家操作。空格分隔，1至512个操作，坐标、up down left right、1起菜单项、ok back bag book fly time tab fork undo redo record save load。fast 自动确认纯文本对话，分歧用 choose:1 等。compact 只回数值。","params_schema":{"type":"object","required":["actions"],"properties":{"actions":{"type":"string"},"compact":{"type":"boolean"},"fast":{"type":"boolean"}}}},
     {"method":PLAN,"name":"compare","description":"只读比较候选路线，已到访范围。传 routes 字符串数组。"},
     {"method":DIFF,"name":"diff","description":"比较两步已记录状态，传 from/to 节点编号。"}
    ]}))
}
fn read<S: State>(p: &Project, t: &Tape<S>, v: &View, studio: bool, small: bool) -> Value {
    let r = &t.nodes[v.node].state.run;
    let mut out = if matches!(v.page, Page::Title | Page::Confirm) || studio {
        json!({})
    } else {
        strategy::observe(p, r, small)
    };
    out["page"] = json!(if studio {
        "Studio".into()
    } else {
        format!("{:?}", v.page)
    });
    out["node"] = json!(v.node);
    out["nodes"] = json!(t.nodes.len());
    out["options_count"] = json!(v.options.len());
    if v.page == Page::Time {
        out["time"] = json!({"turn":v.turn,"last":v.total,"branch":v.branch,"branches":v.branches,"playing":v.playing})
    }
    if !small {
        out["options"] = json!(v.options);
        out["notice"] = json!(v.notice);
        out["cursor"] = json!(v.cursor + 1);
        if v.page == Page::Talk
            && let Some(s) = &r.scene
        {
            let d = &p.scenes[s];
            out["dialogue"] = json!([d.speaker, d.lines[v.line]])
        }
        if v.page == Page::End
            && let Some(s) = &r.end
        {
            out["ending"] = json!(p.scenes[s].lines)
        }
    }
    out
}
fn observe<S: State>(
    In(q): In<Option<Value>>,
    p: Res<Project>,
    actor: Single<(&Tape<S>, &View, Option<&Studio>)>,
) -> BrpResult {
    let (t, v, u) = actor.into_inner();
    Ok(read(
        &p,
        t,
        v,
        u.is_some(),
        q.unwrap_or_default()["compact"] == true,
    ))
}
fn play<S: State>(
    In(q): In<Option<Value>>,
    p: Res<Project>,
    b: Res<Rules<S>>,
    files: Res<Files>,
    actor: Single<(&mut Tape<S>, &mut View, Option<&mut Studio>)>,
) -> BrpResult {
    let q = q.unwrap_or_default();
    let actions: Vec<_> = q["actions"]
        .as_str()
        .unwrap_or("")
        .split_whitespace()
        .take(513)
        .collect();
    if actions.is_empty() || actions.len() > 512 {
        return Ok(json!({"error":"1..512 actions"}));
    }
    let fast = q["fast"] == true;
    let small = q["compact"] == true;
    let (mut t, mut v, mut u) = actor.into_inner();
    let mut done = 0;
    let mut blocked = None;
    for word in actions {
        let mut cmd = word;
        if let Some(n) = word.strip_prefix("choose:") {
            let valid = t
                .now()
                .run
                .scene
                .as_ref()
                .and_then(|key| p.scenes.get(key))
                .is_some_and(|d| {
                    v.line + 1 == d.lines.len()
                        && n.parse::<usize>()
                            .is_ok_and(|answer| (1..=d.choices.len()).contains(&answer))
                });
            if v.page != Page::Talk || !valid {
                blocked = Some("当前没有这个待答选项".into());
                break;
            }
            cmd = n;
        }
        if let Err(e) = shell::send(cmd, &p, &b, &files, &mut t, &mut v, u.as_deref_mut()) {
            blocked = Some(e);
            break;
        }
        done += 1;
        if fast && v.page == Page::Talk {
            if let Err(e) = v.act("skip", &mut t, &p, &b, &files) {
                blocked = Some(e);
                break;
            }
        }
        if v.quit {
            break;
        }
    }
    let mut out = read(&p, &t, &v, u.is_some(), small);
    out["performed"] = json!(done);
    out["blocked"] = if small {
        json!(blocked.is_some())
    } else {
        json!(blocked)
    };
    Ok(out)
}
fn compare<S: State>(
    In(q): In<Option<Value>>,
    p: Res<Project>,
    b: Res<Rules<S>>,
    actor: Single<(&Tape<S>, &View)>,
) -> BrpResult {
    let (t, v) = actor.into_inner();
    if matches!(v.page, Page::Title | Page::Confirm) {
        return Ok(json!({"error":"start a game first"}));
    }
    let routes: Vec<_> = q.unwrap_or_default()["routes"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|s| s.as_str().map(str::to_string))
        .collect();
    Ok(strategy::compare(&p, &b, &t.nodes[v.node].state, &routes))
}
fn diff<S: State>(In(q): In<Option<Value>>, actor: Single<(&Tape<S>, &View)>) -> BrpResult {
    let (t, v) = actor.into_inner();
    let q = q.unwrap_or_default();
    let at = |id: &str| q[id].as_u64().map(|n| n as usize).unwrap_or(v.node);
    let (a, b) = (at("from"), at("to"));
    match (t.nodes.get(a), t.nodes.get(b)) {
        (Some(i), Some(j)) => Ok(strategy::diff(&i.state.run, &j.state.run)),
        _ => Ok(json!({"error":"unknown node"})),
    }
}
fn frame<S: State>(
    In(args): In<Option<Value>>,
    p: Res<Project>,
    b: Res<Rules<S>>,
    mut art: ResMut<Art>,
    actor: Single<(&Tape<S>, &View, Option<&Studio>)>,
) -> BrpResult {
    let (t, v, u) = actor.into_inner();
    shell::draw(&mut art, 13, &p, &b, t, v, u);
    let id = args.unwrap_or_default()["slot"]
        .as_u64()
        .unwrap_or(0)
        .min(24);
    let _ = std::fs::create_dir_all(".work");
    let path = format!(".work/f{id}.png");
    let ok = image::save_buffer(
        &path,
        &art.pixels,
        W as u32,
        H as u32,
        image::ColorType::Rgba8,
    )
    .is_ok();
    Ok(json!({"ok":ok,"slot":id,"targets":art.hits.len(),"trace":t.trace().len()}))
}
pub fn install<S: State>(app: &mut App, port: u16, debug: bool) {
    let mut plugin = RemotePlugin::default()
        .with_method_main(OBS, observe::<S>)
        .with_method_main(PLAY, play::<S>)
        .with_method_main(PLAN, compare::<S>)
        .with_method_main(DIFF, diff::<S>)
        .with_method_main(TOOLS, catalog);
    if debug {
        plugin = plugin.with_method_main("mota/debug_frame", frame::<S>);
    }
    app.add_plugins(plugin);
    let old = app.world_mut().remove_resource::<RemoteMethods>().unwrap();
    let mut limited = RemoteMethods::new();
    for name in [
        OBS,
        PLAY,
        TOOLS,
        PLAN,
        DIFF,
        "rpc.discover",
        "mota/debug_frame",
    ] {
        if let Some(id) = old.get(name) {
            limited.insert(name, *id);
        }
    }
    app.insert_resource(limited);
    if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
        render.insert_resource(RemoteMethods::new());
    }
    app.add_plugins(
        RemoteHttpPlugin::default()
            .with_address(std::net::Ipv4Addr::LOCALHOST)
            .with_port(port),
    );
}
