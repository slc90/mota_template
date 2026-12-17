use crate::{
    game::{Game, Page},
    run::coord,
};
use bevy::{
    prelude::*,
    remote::{BrpResult, RemoteMethods, RemotePlugin, http::RemoteHttpPlugin},
};
use serde_json::{Value, json};

const OBS: &str = "mota/observe";
const ACT: &str = "mota/play";
const TOOLS: &str = "brp_extras/agent_tools";

fn catalog(_: In<Option<Value>>) -> BrpResult {
    Ok(json!({"version":1,"tools":[
        {"method":OBS,"name":"observe","description":"仅阅读当前玩家可见的地图、战损、菜单、可直达的目标和状态。列 A-K，行 1-11。"},
        {"method":ACT,"name":"play","description":"空格分隔，依次操作。选项从1开始；坐标点击只经空地，或用 up down left right。ok back book fly eat undo redo save load loss details guide time record。time 后 left/right seek:N home end tab toggle up/down fork back。每批最多512项。失败立即停下；无改值权限。",
         "params_schema":{"type":"object","required":["actions"],"properties":{"actions":{"type":"string"},"compact":{"type":"boolean"}},"additionalProperties":false}}
    ]}))
}

fn observe(_: In<Option<Value>>, g: Res<Game>) -> BrpResult {
    Ok(state(&g))
}
fn state(g: &Game) -> Value {
    let mut reply = json!({"screen":format!("{:?}",g.page),"notice":g.notice});
    reply["campaign"] = json!(g.tower.campaign);
    if let Some(p) = &g.time.player {
        reply["time"] = json!({"node":p.pos,"last":p.route.len()-1,"branches":p.branches.len(),"playing":p.playing,"speed":crate::history::SPEED[p.speed],"confirm":p.confirm});
    }
    if g.page != Page::Play {
        reply["options"] = json!(g.options());
        reply["cursor"] = json!(g.cursor + 1);
    }
    if matches!(g.page, Page::Title | Page::Confirm | Page::View) {
        reply["continue"] = json!(g.saves.exists(false));
        return reply;
    }
    let r = &g.run;
    reply["hero"] = json!(r.hero);
    reply["floor"] = json!(r.floor + 1);
    reply["name"] = json!(g.room().name);
    reply["events"] = json!(r.events.iter().take(2).collect::<Vec<_>>());
    match g.page {
        Page::Talk => reply["story"] = json!(g.room().talk),
        Page::End => {
            reply["ending"] = json!(g.end_text());
            reply["records"] = json!([r.steps, r.fights]);
        }
        Page::Guide => {
            reply["help"] = json!(
                "棋盘列 A-K 行 1-11。自动寻路仅经过空地。数字选择。F5 save / F9 load，飞楼 fly，手册 book，面包 eat。"
            )
        }
        Page::Play | Page::Book => {
            let mut grid = r.grid().to_vec();
            grid[r.pos] = '@';
            let prev = r.routes();
            reply["at"] = json!(coord(r.pos));
            reply["under"] = json!(r.grid()[r.pos]);
            reply["map"] = json!(
                grid.chunks(crate::data::N)
                    .map(|s| s.iter().collect::<String>())
                    .collect::<Vec<_>>()
            );
            let mut nearby = vec![];
            let mut detail = json!({});
            let mut fights = json!({});
            let mut hazards = json!({});
            for (i, &c) in r.grid().iter().enumerate() {
                if g.tower.book.enemies.contains_key(&c) {
                    let b = g.tower.fight(r, i);
                    fights[coord(i)] = if g.page == Page::Book {
                        json!(b)
                    } else {
                        json!([b.loss, b.critical, b.saving])
                    };
                }
                if !"#XMWP".contains(c) {
                    let cost = g.tower.harm(r, i)
                        + if c == '^' {
                            30 * (g.room().zone as i32 + 1)
                        } else {
                            0
                        };
                    if cost > r.hero.poison {
                        hazards[coord(i)] = json!(cost);
                    }
                }
                if matches!(c, '#' | '.') {
                    continue;
                }
                if prev[i] < grid.len() {
                    nearby.push(format!("{}:{c}", coord(i)));
                }
                let k = c.to_string();
                if detail.get(&k).is_some() {
                    continue;
                }
                if let Some(e) = g.tower.book.enemies.get(&c) {
                    detail[&k] = if g.page == Page::Book {
                        json!({"name":e.0,"hp":e.2,"atk":e.3,"def":e.4,"gold":e.5,"skill":e.6,"battle":g.tower.fight(r,i)})
                    } else {
                        {
                            let b = g.tower.fight(r, i);
                            json!(format!(
                                "{} 损{} +{}G",
                                e.0,
                                b.loss.map(|v| v.to_string()).unwrap_or_else(|| "×".into()),
                                b.gold
                            ))
                        }
                    };
                } else if let Some(item) = g.tower.book.items.get(&c) {
                    detail[&k] = json!(format!("{} +{}", item.0, item.3));
                } else {
                    detail[&k] = json!(match c {
                        'Y' => "黄门",
                        'B' => "蓝门",
                        'R' => "红门",
                        'X' => "银闸",
                        'x' => "拉杆",
                        '/' => "裂墙",
                        '~' => "传送",
                        '^' => "地刺",
                        '<' => "下楼",
                        '>' => "上楼",
                        'M' => "商猫",
                        'W' => "魔女",
                        'P' => "公主",
                        _ => "",
                    })
                }
            }
            reply["symbols"] = detail;
            reply["loss_critical_saving"] = fights;
            reply["danger"] = hazards;
            reply["reachable"] = json!(nearby.join(" "));
            reply["hint"] = json!(g.room().hint);
        }
        _ => {}
    }
    reply
}

fn play(In(p): In<Option<Value>>, mut g: ResMut<Game>) -> BrpResult {
    let actions = p
        .as_ref()
        .and_then(|v| v.get("actions"))
        .and_then(Value::as_str)
        .unwrap_or("");
    let mut done = 0;
    let mut stop = None;
    if actions.trim().is_empty() || actions.split_whitespace().count() > 512 {
        return Ok(json!({"error":"需要 1–512 个 actions"}));
    }
    let start = std::time::Instant::now();
    g.batch = true;
    for cmd in actions.split_whitespace() {
        if g.page == Page::View
            || cmd == "view"
            || (g.agent
                && !g.author
                && (g.page == Page::Replays || (g.page == Page::Title && cmd == "time")))
            || !g.act(cmd)
        {
            stop = Some(cmd);
            break;
        }
        done += 1;
        if g.quit {
            break;
        }
    }
    g.batch = false;
    g.flush();
    let us = start.elapsed().as_micros() as u64;
    let mut out = if p.as_ref().is_some_and(|v| v["compact"] == true) {
        json!({"floor":g.run.floor+1,"at":coord(g.run.pos),"hero":g.run.hero,"steps":g.run.steps,"fights":g.run.fights,"won":g.run.won,"screen":format!("{:?}",g.page),"notice":g.notice})
    } else {
        state(&g)
    };
    out["engine_us"] = json!(us);
    out["performed"] = json!(done);
    out["blocked"] = json!(stop);
    Ok(out)
}

// Author-only: capture the same CPU frame that is uploaded to the desktop sprite.
// Fixed output path, no desktop capture, input injection or filesystem parameters.
fn frame(
    In(p): In<Option<Value>>,
    mut g: ResMut<Game>,
    mut art: ResMut<crate::art::Art>,
) -> BrpResult {
    let p = p.unwrap_or(Value::Null);
    if let Some(cmd) = p["action"].as_str() {
        g.act(cmd);
    }
    let old = art.pointer;
    if let Some(index) = p["hover"].as_str().and_then(crate::run::square) {
        art.pointer = crate::board::board_position(index);
    }
    art.paint(&g, 13);
    art.pointer = old;
    let _ = std::fs::create_dir_all(".work");
    let path = ".work/viewport.png";
    let result = image::save_buffer(
        path,
        &art.pixels,
        crate::art::W as u32,
        crate::art::H as u32,
        image::ColorType::Rgba8,
    );
    Ok(
        json!({"page":format!("{:?}",g.page),"file":path,"error":result.err().map(|e|e.to_string())}),
    )
}

pub fn install(app: &mut App, port: u16, debug: bool) {
    let plugin = RemotePlugin::default()
        .with_method_main(OBS, observe)
        .with_method_main(ACT, play)
        .with_method_main(TOOLS, catalog);
    app.add_plugins(if debug {
        plugin.with_method_main("mota/debug_frame", frame)
    } else {
        plugin
    });
    if !debug {
        let old = app.world_mut().remove_resource::<RemoteMethods>().unwrap();
        let mut player = RemoteMethods::new();
        for name in [OBS, ACT, TOOLS, "rpc.discover"] {
            if let Some(id) = old.get(name) {
                player.insert(name, *id);
            }
        }
        app.insert_resource(player);
        if let Some(render) = app.get_sub_app_mut(bevy::render::RenderApp) {
            render.insert_resource(RemoteMethods::new());
        }
    }
    app.add_plugins(
        RemoteHttpPlugin::default()
            .with_address(std::net::Ipv4Addr::LOCALHOST)
            .with_port(port),
    );
}
