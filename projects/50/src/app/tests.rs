//! Desktop tests drive the production command dispatcher and use the same
//! `Art::hit` rectangles as `mota::canvas`; no saves in the player's directory.
use super::*;
use crate::walk;
use std::{env, fs};

fn assets() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
}

// Exercise real map clicks and the desktop clock. Optionally keep the pre-GPU
// RGBA frames (640×422, 30 fps) for comparing animation between builds.
#[test]
#[ignore = "requires imported 51.zip and a Chinese system font"]
fn opening_walk_frames() {
    use std::io::{BufWriter, Write};
    let assets = assets();
    let dir = env::var_os("TOWER50_TEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join(format!("tower50-motion-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut output =
        env::var_os("TOWER50_PREVIEW_RGBA").map(|p| BufWriter::new(fs::File::create(p).unwrap()));
    let mut art = Art::blank(&assets, 640, 422).unwrap();
    let mut v = Visual::load(&assets).unwrap();
    v.fonts(&mut art);
    let d = Data::load(&assets).unwrap();
    let mut g = Game::new(dir.clone(), d, v, 1, false);
    for cmd in ["start", "pick:1", "pick:1", "ok"] {
        press(&mut g, &mut art, cmd);
    }
    assert_eq!(g.h.state().flag("addhp"), 0);
    // Capture ordinary walking instead of skipping across open corridors.
    g.input("settings");
    press(&mut g, &mut art, "pick:6");
    g.input("back");
    assert!(!g.click_direct);
    let mut tick = 0;
    for (target, pause) in [
        ("", 14),
        ("5:10", 7),
        ("6:9", 8),
        ("5:1", 3),
        ("4:1", 4),
        ("3:1", 6),
        ("1:1", 13),
        ("1:11", 12),
        ("5:9", 36),
    ] {
        if !target.is_empty() {
            let cmd = format!("map:{target}");
            g.draw(&mut art, tick);
            let ([x, y, w, h], _) = art.hits.iter().find(|(_, c)| c == &cmd).unwrap();
            assert_eq!(art.hit((x + w / 2, y + h / 2)), Some(cmd.clone()));
            g.input(&cmd);
        }
        let mut idle = 0;
        while idle < pause {
            g.draw(&mut art, tick);
            if let Some(out) = &mut output {
                out.write_all(&art.pixels).unwrap();
            }
            g.update(1. / 30.);
            if g.pending.is_empty() && g.animation <= 0. && g.scene_elapsed.is_none() {
                idle += 1;
            }
            tick += 1;
            assert!(tick < 600, "movement stalled at {target}");
        }
    }
    if let Some(mut out) = output {
        out.flush().unwrap();
    }
    assert_eq!(g.h.state().f, 3);
    assert!(g.h.state().prompt.is_some());
    drop(g);
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
#[ignore = "requires imported 51.zip"]
fn feature_mode_routes() {
    let d = Data::load(&assets()).unwrap();
    for (base, steps, hp, end) in [
        (
            include_str!("../../routes/pure-ne.walk"),
            5708,
            299,
            "特性版-NE（生命）",
        ),
        (
            include_str!("../../routes/pure-te.walk"),
            5665,
            3071,
            "特性版-TE（生命）",
        ),
    ] {
        // The disappearing elder on 16F grants two dialogue steps. Until
        // consumed, the enhanced wand must still be used next to a staircase.
        let path = base.replacen("/2 /2 @1", "/1 /2 @1", 1).replacen(
            "10,11 11,11 11,11 /1",
            "10,11 11,11 11,11 /1 lu",
            1,
        );
        let h = walk::run(&d, &path).unwrap();
        assert_eq!(
            (h.step(), h.state().hp, h.state().end.as_deref()),
            (steps, hp, Some(end))
        );
        assert_eq!(h.state().flag("addhp"), 0);
        let copy = play::decode(&d, &play::encode(&h, false).unwrap()).unwrap();
        assert!(copy.state() == h.state());
    }
}

/// Use the *desktop* command dispatcher, not just the walkthrough helper. In
/// particular, a legal inventory action is useless if its HUD slot is missing.
fn play_action(g: &mut Game, a: &mut Art, action: &Action) {
    if let Some(dir) = action.direction() {
        g.input(dir);
        return;
    }
    match action {
        Action::Turn => g.input("turn"),
        Action::Choose(i) => {
            let p = g.h.state().prompt.as_ref().expect("no prompt");
            if p.choices.is_empty() {
                g.input("ok");
            } else {
                press(g, a, &format!("pick:{i}"));
            }
        }
        Action::Use(id) => {
            let key = format!("item:{id}");
            press(g, a, &key);
            if g.selected.as_ref() == Some(id) {
                press(g, a, &key);
            }
        }
        Action::Fly(f) => {
            g.input("fly");
            assert!(g.panel == Panel::Fly, "{}", g.toast);
            let dst = g
                .floors
                .iter()
                .position(|&n| n == *f as usize)
                .expect("floor not listed");
            for _ in 0..g.cursor.abs_diff(dst) {
                g.input(if dst > g.cursor { "up" } else { "down" });
            }
            g.input("ok");
        }
        _ => panic!("unexpected route action {action:?}"),
    }
}

#[test]
#[ignore = "requires imported 51.zip and a Chinese system font"]
fn complete_campaign_and_desktop_replay() {
    let root = assets();
    let mut a = Art::blank(&root, 640, 422).unwrap();
    let mut v = Visual::load(&root).unwrap();
    v.fonts(&mut a);
    let dir = env::var_os("TOWER50_TEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join(format!("tower50-ending-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut g = Game::new(dir.clone(), Data::load(&root).unwrap(), v, 1, true);
    for (route, steps, hp, atk, def, money, end) in [
        (
            include_str!("../../routes/first10.walk"),
            1371,
            1330,
            29,
            41,
            207,
            None,
        ),
        (
            include_str!("../../routes/pure-ne.walk"),
            5706,
            299,
            441,
            420,
            1118,
            Some("纯净版-NE（生命）"),
        ),
        (
            include_str!("../../routes/pure-te.walk"),
            5663,
            3071,
            417,
            403,
            3340,
            Some("纯净版-TE（生命）"),
        ),
    ] {
        let mut reference = walk::run(&g.d, route).unwrap();
        let s = reference.state();
        assert_eq!(reference.step(), steps);
        assert_eq!((s.hp, s.atk, s.def, s.money), (hp, atk, def, money));
        assert_eq!(s.end.as_deref(), end);
        assert_eq!(
            (s.flag("开启特性"), s.flag("addhp")),
            (&serde_json::json!(0), &serde_json::json!(0))
        );
        let actions = reference.past();
        let mut recording = play::decode(&g.d, &play::encode(&reference, true).unwrap()).unwrap();
        assert_eq!(recording.step(), 0);
        recording.seek(steps);
        assert!(
            recording.state() == s,
            "end state changed after exporting single recording"
        );
        drop(recording);
        g.start();
        let mut scenes = 0;
        let mut visited = std::collections::BTreeSet::new();
        for (index, action) in actions.iter().enumerate() {
            reference.seek(index + 1);
            play_action(&mut g, &mut a, action);
            let floor = g.h.state().f;
            if g.scene_elapsed.is_some() {
                scenes += 1;
                g.update(g.h.state().script.scene.duration() / 2.);
                if scenes <= 4 || matches!(floor, 10 | 40 | 49 | 50) {
                    shot(&g, &mut a, &format!("scene-{floor:02}-{scenes:02}"));
                }
                if scenes % 2 == 1 {
                    g.input("skip");
                } else {
                    g.update(40.);
                }
                assert!(g.scene_elapsed.is_none());
            }
            if visited.insert(floor) {
                shot(&g, &mut a, &format!("floor-{floor:02}"));
            }
            assert!(
                reference.state() == g.h.state(),
                "UI diverged on input {} {action:?} at {floor}F: {}",
                index + 1,
                g.toast
            );
            if index == steps / 2 {
                g.flush();
                let loaded = play::read(&g.d, &dir.join("saves/auto.mtr50")).unwrap();
                assert!(loaded.state() == g.h.state());
                g.preview(loaded);
            }
        }
        assert!(scenes > 0, "no animated events");
        assert_eq!(g.panel == Panel::End, end.is_some());
        assert_eq!(g.h.state().f, if end.is_some() { 50 } else { 11 });
        let output = play::encode(&g.h, false).unwrap();
        let loaded = play::decode(&g.d, &output).unwrap();
        assert!(loaded.state() == reference.state());
        if end.is_some() {
            assert!(visited.contains(&44) && visited.contains(&49));
            shot(&g, &mut a, &format!("ending-{hp}"));
        }
    }
    drop(g);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "requires imported 51.zip"]
fn decode_original_audio() {
    use bevy::audio::{AudioSource, Decodable};
    let mut files = 0;
    for entry in fs::read_dir(assets().join("audio")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "mp3") {
            continue;
        }
        let audio = AudioSource {
            bytes: fs::read(&path).unwrap().into(),
        };
        let decoder = audio.decoder();
        assert!(
            decoder.take(16_384).any(|n| n.is_finite()),
            "{}",
            path.display()
        );
        files += 1;
    }
    assert_eq!(files, 26);
}

fn shot(game: &Game, a: &mut Art, name: &str) {
    game.draw(a, 0);
    assert_eq!(a.dimensions(), (640, 422));
    assert!(
        a.hits.iter().all(|([x, y, w, h], _)| *x >= 0
            && *y >= 0
            && x + w <= 640
            && y + h <= 422
            && *h > 0
            && *w > 0),
        "{name}: invalid click target"
    );
    if let Some(folder) = env::var_os("TOWER50_PROOF_DIR") {
        let dir = PathBuf::from(folder);
        fs::create_dir_all(&dir).unwrap();
        image::save_buffer(
            dir.join(format!("{name}.png")),
            &a.pixels,
            640,
            422,
            image::ColorType::Rgba8,
        )
        .unwrap();
    }
}

fn press(g: &mut Game, a: &mut Art, action: &str) {
    g.draw(a, 0);
    let ([x, y, w, h], _) = a
        .hits
        .iter()
        .rev()
        .find(|(_, cmd)| cmd == action)
        .unwrap_or_else(|| panic!("missing button {action}"));
    let cmd = a.hit((x + w / 2, y + h / 2)).unwrap();
    assert_eq!(action, cmd);
    g.input(&cmd);
    for _ in 0..600 {
        g.update(1. / 30.);
        if g.pending.is_empty() && g.animation <= 0. && g.scene_elapsed.is_none() {
            return;
        }
    }
    panic!("movement did not finish");
}

#[test]
#[ignore = "requires imported 51.zip and a Chinese system font"]
fn native_controls_slots_replay_and_panels() {
    let assets = assets();
    let dir = env::var_os("TOWER50_TEST_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(env::temp_dir)
        .join(format!("tower50-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut art = Art::blank(&assets, 640, 422).unwrap();
    let mut v = Visual::load(&assets).unwrap();
    v.fonts(&mut art);
    let d = Data::load(&assets).unwrap();
    let mut g = Game::new(dir.clone(), d, v, 1, true);
    let a = &mut art;
    assert!(g.title);
    assert_eq!(g.key(KeyCode::KeyS), Some("save"));
    assert_eq!(g.key(KeyCode::KeyD), Some("load"));
    shot(&g, a, "title");
    press(&mut g, a, "start");
    shot(&g, a, "feature");
    press(&mut g, a, "pick:1");
    shot(&g, a, "healing");
    press(&mut g, a, "pick:1");
    shot(&g, a, "wand-note");
    press(&mut g, a, "ok");
    assert_eq!(g.h.step(), 3);
    assert_eq!(g.h.state().flag("开启特性"), 0);
    assert_eq!(g.h.state().flag("addhp"), 0);
    shot(&g, a, "start-map");
    g.input("keys");
    shot(&g, a, "key-guide");
    press(&mut g, a, "back");
    g.input("browse");
    press(&mut g, a, "mark");
    assert!(g.marked.contains(&1));
    g.input("back");
    g.input("stats");
    assert_eq!(g.statistics.len(), 5);
    g.input("right");
    assert!(g.statistics[1].contains("共有怪物11个，总金币数34。"));
    assert!(g.statistics[2].contains("共有怪物11个，总金币数34。"));
    shot(&g, a, "statistics");
    g.input("back");
    g.input("cursor");
    for _ in 0..12 {
        g.input("left");
    }
    assert_eq!(g.map_cursor, Some((1, 11)));
    g.input("back");
    g.input("cursor");
    assert_eq!(g.map_cursor, Some((1, 11)));
    press(&mut g, a, "map:5:10");
    assert_eq!(g.map_cursor, Some((5, 10)));
    shot(&g, a, "cursor");
    g.input("back");
    for cmd in ["wait", "7", "ok"] {
        g.input(cmd);
    }
    assert_eq!(g.h.step(), 3, "gentle click is disabled");
    press(&mut g, a, "map:5:10");
    assert_eq!(g.h.state().pos(), (5, 10));
    assert_eq!(g.h.state().item("yellowKey"), 1);
    press(&mut g, a, "map:6:9");
    assert_eq!(g.h.state().tile(1, 6, 9), 0);
    assert_eq!(g.h.state().item("yellowKey"), 0);
    let expected = g.h.state().clone();
    press(&mut g, a, "save");
    press(&mut g, a, "slot:1");
    assert!(dir.join("saves/slot-1.mtr50").is_file());
    g.input("undo");
    assert_eq!(g.h.state().item("yellowKey"), 1);
    g.input("redo");
    assert_eq!(g.h.state(), &expected);
    g.input("undo");
    g.input("turn");
    assert_eq!(g.h.branches(), 2);
    g.input("time");
    shot(&g, a, "timeline");
    press(&mut g, a, "up");
    assert_eq!(g.h.state(), &expected);
    press(&mut g, a, "tree");
    press(&mut g, a, "export");
    press(&mut g, a, "back");
    press(&mut g, a, "load");
    shot(&g, a, "load");
    press(&mut g, a, "slot:1");
    assert_eq!(g.h.state(), &expected);
    assert_eq!(g.h.branches(), 1);
    g.input("help");
    shot(&g, a, "help");
    g.input("back");
    assert!(g.h.state().prompt.is_none());
    press(&mut g, a, "settings");
    shot(&g, a, "settings");
    press(&mut g, a, "pick:0");
    press(&mut g, a, "keyboard");
    shot(&g, a, "keyboard");
    press(&mut g, a, "back");
    // Reach jail by walking and responding to actual opening events.
    let h = walk::run(&g.d, "/2 /2 5,10 6,9 5,1 4,1 3,1 1,1 @2 1,11 @3 5,9 @2").unwrap();
    g.preview(h);
    assert_eq!(
        (g.h.state().hp, g.h.state().atk, g.h.state().def),
        (400, 10, 10)
    );
    shot(&g, a, "jail");
    g.input("browse");
    shot(&g, a, "browse");
    g.input("back");
    // Verify the renderer and hit regions in dense manual/preview examples.
    let mut fixture = expected.clone();
    fixture.x = 2;
    fixture.y = 1;
    fixture.give("book", 1);
    fixture.atk = 13;
    fixture.def = 12;
    fixture.visited.extend(2..=5);
    fixture.set_flag("fly", true);
    g.preview(History::new(fixture));
    shot(&g, a, "damage");
    press(&mut g, a, "item:book");
    shot(&g, a, "manual");
    press(&mut g, a, "monster:0");
    shot(&g, a, "detail");
    g.input("back");
    g.input("back");
    press(&mut g, a, "item:fly");
    shot(&g, a, "fly");
    assert!(g.panel == Panel::Fly);
    press(&mut g, a, "up");
    press(&mut g, a, "ok");
    assert_eq!(g.h.state().f, 2);
    g.input("settings");
    g.input("pick:10");
    g.input("ok");
    assert!(g.title);
    press(&mut g, a, "replay");
    shot(&g, a, "records");
    assert_eq!(g.records.len(), 2);
    press(&mut g, a, "pick:0");
    assert!(g.playing);
    for _ in 0..100 {
        g.update(0.2);
    }
    assert_eq!(g.h.total(), g.h.step());
    assert_eq!(g.h.state(), &expected);
    assert!(g.watching);
    let auto = dir.join("saves/auto.mtr50");
    let original = fs::read(&auto).unwrap();
    g.input("undo");
    g.flush();
    assert_eq!(fs::read(&auto).unwrap(), original);
    g.input("turn");
    assert!(!g.watching);
    g.flush();
    assert_ne!(fs::read(&auto).unwrap(), original);

    // The first locked door must not be skippable, even by an imported
    // recording. After opening it we can cross the empty corridor instantly.
    let start = walk::run(&g.d, "/2 /2 @1").unwrap();
    assert!(play::advance(start.state(), &g.d, &Action::Direct(11, 1)).is_err());
    assert!(play::advance(start.state(), &g.d, &Action::Direct(5, 10)).is_err());
    assert!(play::advance(start.state(), &g.d, &Action::Direct(255, 255)).is_err());
    let corridor = walk::run(&g.d, "/2 /2 5,10 6,9 @1").unwrap();
    let at = corridor.step();
    let mut empowered = corridor.state().clone();
    empowered.set_flag("开启特性", true);
    empowered.set_flag("对话能量", 2);
    assert!(play::advance(&empowered, &g.d, &Action::Direct(11, 1)).is_err());
    g.preview(corridor);
    g.input("map:11:1");
    assert_eq!(g.h.step(), at + 1);
    assert_eq!(g.h.state().pos(), (11, 1));
    assert!(matches!(g.h.previous(), Some((_, Action::Direct(11, 1)))));
    g.input("undo");
    g.input("settings");
    press(&mut g, a, "pick:6");
    g.input("back");
    g.input("map:11:1");
    assert_eq!(g.route_end(), (11, 1));
    assert!(!g.pending.is_empty());
    shot(&g, a, "route");
    g.input("map:11:1");
    assert_eq!(g.h.state().pos(), (11, 1));
    assert!(g.pending.is_empty());
    assert_eq!(g.h.step(), at + 2);
    let saved = play::encode(&g.h, false).unwrap();
    let replay = play::decode(&g.d, &saved).unwrap();
    assert_eq!(replay.state(), g.h.state());
    assert_eq!(replay.branches(), 2);
    drop(g);
    fs::remove_dir_all(&dir).unwrap();
}
