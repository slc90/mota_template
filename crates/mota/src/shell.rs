//! One local player is a combination of independent components. Tools address
//! the same command boundary, never the world mutably via arbitrary reflection.
use crate::{
    controls::{Files, Page, View},
    paint::Art,
    rules::{Rules, State},
    studio::Studio,
    tape::Tape,
    world::Project,
};
use bevy::prelude::*;
#[derive(Component, Default)]
pub(crate) struct Input(pub Option<String>);
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
pub enum Stage {
    Input,
    Resolve,
    Animate,
    Present,
    Persist,
}
pub(crate) fn send<S: State>(
    cmd: &str,
    p: &Project,
    b: &Rules<S>,
    files: &Files,
    t: &mut Tape<S>,
    v: &mut View,
    studio: Option<&mut Studio>,
) -> Result<(), String> {
    if let Some(u) = studio {
        v.revision += 1;
        v.notice.clear();
        v.cue.clear();
        let res = if cmd == "reload" && files.data_only {
            Err("请用项目配套的 Studio 查看录像".into())
        } else if cmd == "reload" {
            let path = files.imported.as_ref().unwrap_or(&files.auto);
            Tape::load(path, p, b).map(|loaded| {
                *t = loaded;
                v.node = t.cursor;
                v.notice = "已刷新当前记录".to_owned()
            })
        } else {
            u.act(cmd, p, &t.now().run, &b.info, &t.trace())
        };
        v.cue = std::mem::take(&mut u.cue);
        v.quit = u.quit;
        if let Err(msg) = &res {
            v.notice = msg.clone()
        }
        res
    } else {
        v.act(cmd, t, p, b, files)
    }
}
pub(crate) fn draw<S: State>(
    a: &mut Art,
    tick: usize,
    p: &Project,
    b: &Rules<S>,
    t: &Tape<S>,
    v: &View,
    u: Option<&Studio>,
) {
    a.reset(tick);
    if let Some(u) = u {
        u.draw(a, p, &t.now().run, &b.info, &t.trace());
        if !v.notice.is_empty() {
            a.rect([330, 748, 250, 40], 0x101326);
            a.fit(340, 758, 230, 17, 0xf4cc93, &v.notice)
        }
    } else {
        crate::ui::draw(a, p, &t.nodes[v.node].state.run, v, tick)
    }
}
fn step<S: State>(
    p: Res<Project>,
    b: Res<Rules<S>>,
    files: Res<Files>,
    time: Res<Time>,
    mut actors: Query<(&mut Tape<S>, &mut View, &mut Input, Option<&mut Studio>)>,
) {
    for (mut t, mut v, mut input, mut u) in &mut actors {
        if let Some(cmd) = input.0.take() {
            let _ = send(&cmd, &p, &b, &files, &mut t, &mut v, u.as_deref_mut());
        }
        if v.page == Page::Time && v.playing {
            v.clock += time.delta_secs() * v.speed;
            let mut advanced = false;
            while v.turn < v.total {
                let state = &t.nodes[v.route[v.turn]].state.run;
                let delay = state.scene.as_ref().map_or(0.48, |id| {
                    (p.scenes[id]
                        .lines
                        .iter()
                        .map(|line| line.chars().count())
                        .sum::<usize>() as f32
                        / 13.)
                        .clamp(2.0, 10.)
                });
                if v.clock < delay {
                    break;
                }
                v.clock -= delay;
                v.turn += 1;
                advanced = true;
            }
            if advanced {
                v.sync(&p, &t);
                v.revision += 1;
                v.cue = t.nodes[v.node].cue.into();
            }
            if v.turn == v.total {
                v.playing = false;
            }
        }
    }
}
fn persist<S: State>(
    p: Res<Project>,
    files: Res<Files>,
    mut actors: Query<(&Tape<S>, &mut View)>,
    mut exit: MessageWriter<AppExit>,
) {
    for (t, mut v) in &mut actors {
        if let Err(e) = v.flush(t, &p, &files) {
            // A later move retries. Don't spin on an unwritable directory every frame.
            v.dirty = false;
            v.notice = e;
            v.revision += 1;
        }
        if v.quit {
            exit.write(AppExit::Success);
        }
    }
}
pub fn timeline<S: State>(app: &mut App) {
    app.configure_sets(
        Update,
        (Stage::Input, Stage::Resolve, Stage::Animate, Stage::Present).chain(),
    )
    .add_systems(Update, step::<S>.in_set(Stage::Resolve))
    .add_systems(Last, persist::<S>.in_set(Stage::Persist));
}
