use super::*;
use std::{path::Path, sync::OnceLock};

fn data() -> &'static Data {
    static DATA: OnceLock<Data> = OnceLock::new();
    DATA.get_or_init(|| Data::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")).unwrap())
}

fn trigger(s: &mut State, f: usize, x: i32, y: i32) {
    let d = data();
    s.f = f;
    s.script.scene = Scene::default();
    push(s, &d.floors[f]["events"][format!("{x},{y}")], x, y);
    run(s, d);
}

fn advance(s: &mut State, indices: &[usize]) {
    for &i in indices {
        assert!(s.prompt.is_some());
        s.script.scene = Scene::default();
        choose(s, data(), i);
    }
}

#[test]
#[ignore = "requires imported 51.zip"]
fn prison_and_thief() {
    let d = data();
    let mut s = State::new(d);
    trigger(&mut s, 3, 5, 9);
    advance(&mut s, &[0; 5]);
    assert_eq!((s.f, s.pos(), s.hp, s.atk, s.def), (2, (3, 8), 400, 10, 10));
    assert!(s.disabled(3, 5, 9));
    trigger(&mut s, 2, 3, 7);
    advance(&mut s, &[0]);
    assert_eq!(d.id(s.tile(2, 1, 9)), "thief");
    assert_eq!(s.tile(2, 2, 7), 0);
    assert!(s.disabled(2, 3, 7));
    assert_eq!(s.script.scene.duration(), 1.0); // 200 ms door + 4 steps
    let mut before = s.clone();
    s.script.scene.rewind(&mut before, 50);
    assert_eq!(d.id(before.tile(2, 3, 7)), "thief");
    assert_eq!(before.tile(2, 1, 9), 0);
}

#[test]
#[ignore = "requires imported 51.zip"]
fn curtain_audio_and_teleport_timing() {
    let d = data();
    let mut s = State::new(d);
    (s.x, s.y) = (5, 9);
    trigger(&mut s, 3, 5, 9);
    assert_eq!(s.script.scene.duration(), 0.5);
    assert_eq!(s.script.scene.cue(-0.01, 0.).as_deref(), Some("3F"));
    advance(&mut s, &[0, 0]);
    let scene = &s.script.scene;
    assert_eq!(scene.duration(), 2.0);
    assert_eq!(scene.cue(0.49, 0.5).as_deref(), Some("zone"));
    assert_eq!(scene.cue(0.5, 0.79), None);
    assert_eq!(scene.cue(0.79, 0.8).as_deref(), Some("zone"));
    let mut before = s.clone();
    assert_eq!(scene.rewind(&mut before, 1000), 0.5);
    assert_eq!((before.f, before.pos(), before.hp), (3, (5, 9), 1000));
    assert_eq!(d.id(before.tile(3, 5, 7)), "redKing");
    assert_eq!((s.f, s.pos(), s.hp), (2, (3, 8), 400));
    assert!(s.has("__curtain__"));
    advance(&mut s, &[0, 0, 0]);
    assert_eq!(s.script.scene.duration(), 0.5);
    assert!(!s.has("__curtain__"));
}

#[test]
#[ignore = "requires imported 51.zip"]
fn elevator_changes_only_the_displayed_floor() {
    let d = data();
    let mut s = State::new(d);
    s.set_flag("营救公主", true);
    trigger(&mut s, 24, 6, 2);
    let mut frame = s.clone();
    assert_eq!(s.script.scene.rewind(&mut frame, 640), 1.0);
    assert_eq!(frame.f, 29);
    assert!(!s.visited.contains(&29));
    assert_eq!((s.f, s.pos()), (50, (6, 7)));
    assert!(!s.has("__curtain__"));
}

#[test]
#[ignore = "requires imported 51.zip"]
fn simultaneous_bats_and_reproducible_frames() {
    use crate::visual::Visual;
    use mota::paint::Art;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    let v = Visual::load(&root).unwrap();
    let mut a = Art::blank(&root, 640, 422).unwrap();
    let d = data();
    let mut s = State::new(d);
    trigger(&mut s, 20, 6, 8);
    let scene = &s.script.scene;
    // All eight bats at once, one step plus fade-out, then the vampire appears.
    assert_eq!(scene.duration(), 2.562);
    let mut render = |t| {
        a.reset(0);
        scene.draw(&mut a, &v, &s, d, 0, t);
        a.pixels.clone()
    };
    let mid = render(0.5);
    assert!(mid != render(2.3));
    assert!(mid == render(0.5));
    let end = render(scene.duration());
    a.reset(0);
    v.game(&mut a, &s, d, 0, (0, 0));
    assert!(end == a.pixels);
}

#[test]
#[ignore = "requires imported 51.zip"]
fn trader_then_dialogue_and_replay() {
    let d = data();
    let mut s = State::new(d);
    s.f = 6;
    s.money = 50;
    common(&mut s, d, "商人", vec![6.into(), 8.into(), 4.into()], 8, 4);
    run(&mut s, d);
    let mut replay = s.clone();
    choose(&mut s, d, 99);
    assert_eq!(s, replay);
    advance(&mut s, &[0]);
    advance(&mut replay, &[0]);
    assert_eq!(s, replay);
    assert_eq!((s.item("blueKey"), s.money), (1, 0));
    assert!(s.has("MT6@8@4@A"));
    common(
        &mut s,
        d,
        "对话",
        vec![6.into(), 8.into(), 4.into(), 1.into()],
        8,
        4,
    );
    run(&mut s, d);
    advance(&mut s, &[0]);
    assert!(s.has("对话602") && s.disabled(6, 8, 4));
    assert_eq!(s.flag("对话能量"), 2);
}

#[test]
#[ignore = "requires imported 51.zip"]
fn altar_reprices_and_breaks() {
    let mut s = State::new(data());
    s.money = 60;
    trigger(&mut s, 12, 6, 9);
    advance(&mut s, &[1, 0, 2, 3]);
    assert_eq!((s.money, s.atk, s.hp, s.def), (0, 104, 1200, 100));
    assert_eq!(s.flag("2区购买atk"), 4);
    assert_eq!(s.flag("2区购买hp"), 200);
    assert_eq!(s.flag("times1"), 2);
    assert!(s.prompt.is_none());
}

#[test]
#[ignore = "requires imported 51.zip"]
fn skeleton_ambush() {
    let d = data();
    let mut s = State::new(d);
    trigger(&mut s, 10, 6, 5);
    advance(&mut s, &[0]);
    assert_eq!(s.script.scene.duration(), 2.12);
    assert_eq!(d.id(s.tile(10, 6, 1)), "skeletonCaptain");
    assert_eq!(d.id(s.tile(10, 6, 3)), "specialDoor");
    for x in 5..=7 {
        for y in 4..=6 {
            if (x, y) != (6, 5) {
                assert_eq!(d.class(s.tile(10, x, y)), "enemys");
                s.set_tile(10, x, y, 0);
            }
        }
    }
    run(&mut s, d);
    assert_eq!(s.tile(10, 6, 3), 0);
}

#[test]
#[ignore = "requires imported 51.zip"]
fn zero_hp_exception_and_knight_waves() {
    let d = data();
    let mut s = State::new(d);
    s.hp = 1;
    s.set_flag("开启特性", 1);
    trigger(&mut s, 32, 6, 10);
    advance(&mut s, &[0, 0]);
    assert_eq!((s.hp, s.money), (0, 100));
    assert!(s.end.is_none());
    s.hp = 1000;
    s.def = 1000;
    s.atk = 1000;
    trigger(&mut s, 40, 6, 7);
    advance(&mut s, &[0]);
    assert_eq!(s.script.scene.duration(), 1.95);
    let mut impact = s.clone();
    s.script.scene.rewind(&mut impact, 500);
    assert_eq!(impact.money, 100);
    assert_eq!(d.id(impact.tile(40, 6, 7)), "ghostSkeleton");
    assert_eq!(d.id(impact.tile(40, 4, 4)), "ghostSkeleton");
    assert_eq!(s.money, 205);
    advance(&mut s, &[0; 5]);
    assert!(s.has("402"));
    assert_eq!(s.money, 800);
    assert_eq!(s.enemy(d, "yellowKnight")["special"], 0);
    assert_eq!(d.id(s.tile(40, 6, 1)), "upFloor");
    assert_eq!(d.id(s.tile(40, 2, 2)), "yellowKey");
}

#[test]
#[ignore = "requires imported 51.zip"]
fn late_seal_only_once_then_true_ending() {
    let d = data();
    let mut s = State::new(d);
    trigger(&mut s, 50, 6, 5);
    advance(&mut s, &[0; 14]);
    assert!(s.has("与50层小偷对话"));
    trigger(&mut s, 49, 6, 6);
    advance(&mut s, &[0]);
    for (x, y) in [(6, 2), (5, 3), (7, 3), (6, 4)] {
        s.set_tile(49, x, y, 0);
    }
    run(&mut s, d);
    advance(&mut s, &[0]);
    assert!(s.has("TE") && s.prompt.is_none());
    assert_eq!(s.enemy(d, "redKing")["hp"], 500);
    s.f = 50;
    push(&mut s, &d.floors[50]["afterBattle"]["6,5"], 6, 5);
    run(&mut s, d);
    advance(&mut s, &[0, 1]);
    assert_eq!(s.end.as_deref(), Some("纯净版-TE（最高攻击）"));
    assert_eq!(s.hp, s.atk);
}
