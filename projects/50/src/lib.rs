//! Native desktop player for the supplied 50 层魔塔 Ver 3.0 data.
mod app;
mod automatic;
mod book;
mod combat;
mod dialog;
mod events;
mod expr;
mod model;
mod movement;
mod play;
mod visual;
mod walk;

use app::Game;
use bevy::prelude::App;
use model::Data;
use mota::{
    canvas::{self, Desktop},
    paint::Art,
};
use std::{
    fs,
    path::{Path, PathBuf},
};

fn project_root() -> PathBuf {
    if let Ok(exe) = std::env::current_exe()
        && let Some(root) = exe.parent()
        && root.join("assets/tower.json").is_file()
    {
        return root.to_owned();
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn route(d: &Data, file: &Path) -> Result<play::History, String> {
    let text = fs::read_to_string(file)
        .map_err(|e| format!("无法读取路线文件 {}：{e}", file.display()))?;
    let h = walk::run(d, &text)?;
    let saved = play::encode(&h, false)?;
    let replay = play::decode(d, &saved)?;
    if h.state() != replay.state() || h.step() != replay.step() {
        return Err("录像复跑不一致".into());
    }
    println!(
        "{} steps; replay OK\n{}",
        h.step(),
        walk::report(h.state(), false)
    );
    Ok(h)
}

pub fn run() -> Result<(), String> {
    let root = project_root();
    let assets = root.join("assets");
    let d = Data::load(&assets)?;
    let mut args = std::env::args_os().skip(1);
    let mut history = None;
    let mut replay = None;
    let mut record = None;
    let mut check = false;
    let mut screenshot = None;
    let mut smoke = false;
    let mut silent = false;
    let mut zoom = 1;
    while let Some(arg) = args.next() {
        let mut path = || args.next().map(PathBuf::from).ok_or("参数后需要文件名");
        match arg.to_str().unwrap_or("") {
            "--walk" => history = Some(route(&d, &path()?)?),
            "--replay" => replay = Some(path()?),
            "--record" => record = Some(path()?),
            "--check" => check = true,
            "--smoke" => smoke = true,
            "--silent" => silent = true,
            "--shot" => screenshot = Some(path()?),
            "--zoom" => {
                zoom = match args.next().and_then(|n| n.to_str()?.parse::<u32>().ok()) {
                    Some(n @ 1..=4) => n,
                    _ => return Err("--zoom 需要 1 到 4 的整数".into()),
                }
            }
            name if name.ends_with(".mtr50") => replay = Some(PathBuf::from(arg)),
            other => return Err(format!("未知选项 {other}")),
        }
    }
    if replay.is_some() && history.is_some() {
        return Err("请只指定一条路线或一份录像".into());
    }
    let replay = replay.map(|p| play::read(&d, &p)).transpose()?;
    if let Some(p) = record {
        play::write(
            history.as_ref().ok_or("--record 需要配合 --walk 使用")?,
            &p,
            true,
        )?;
    }
    if history.is_some() && screenshot.is_none() && !check && !smoke {
        return Ok(());
    }
    let mut art = Art::blank(&assets, 640, 422)?;
    let mut v = visual::Visual::load(&assets)?;
    v.fonts(&mut art);
    if check {
        if let Some(h) = &replay {
            println!(
                "{} steps; {} branches; recording OK",
                h.total(),
                h.branches()
            );
        }
        let mut state = model::State::new(&d);
        state.give("book", 1);
        state.set_flag("显示详细信息", true);
        for f in 0..d.floors.len() {
            state.f = f;
            art.reset(0);
            v.game(&mut art, &state, &d, 0, (0, 0));
            let count = art
                .hits
                .iter()
                .filter(|(_, cmd)| cmd.starts_with("map:"))
                .count();
            if count != 121 {
                return Err(format!("MT{f} 地图区域只有 {count} 格"));
            }
            v.book(&mut art, &state, &d, 0, 0);
        }
        println!(
            "{} maps, {} enemies, {} items; 640x422 render OK",
            d.floors.len(),
            d.enemies.as_object().map_or(0, |m| m.len()),
            d.items.as_object().map_or(0, |m| m.len())
        );
        if screenshot.is_none() && !smoke {
            return Ok(());
        }
    }
    let mut game = Game::new(root, d, v, zoom, !silent);
    if let Some(h) = history {
        game.preview(h);
    } else if let Some(h) = replay {
        game.watch(h);
    }
    if let Some(p) = screenshot {
        game.draw(&mut art, 0);
        image::save_buffer(p, &art.pixels, 640, 422, image::ColorType::Rgba8)
            .map_err(|e| e.to_string())?;
        if !smoke {
            return Ok(());
        }
    }
    if smoke {
        game.smoke();
    }
    let mut app = App::new();
    app.insert_resource(art).insert_resource(game);
    canvas::install::<Game>(
        &mut app,
        "50层魔塔  Ver 3.0".into(),
        &assets,
        smoke,
        silent,
        false,
    );
    if app.run().is_error() {
        return Err("游戏窗口异常退出".into());
    }
    Ok(())
}
