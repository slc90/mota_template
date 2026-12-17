//! Short-lived desktop tracks. No gameplay command waits for these to finish.
use crate::{
    controls::{Page, View},
    rules::State,
    tape::Tape,
};
use bevy::prelude::{Component, Query, Res, Time};
#[derive(Default, Component)]
pub(crate) struct Feedback {
    revision: u64,
    node: usize,
    age: f32,
    path: Vec<usize>,
    delta: i32,
    travel: bool,
}
#[derive(Clone, Copy)]
pub(crate) struct Pose {
    pub from: usize,
    pub to: usize,
    pub blend: f32,
    pub burst: f32,
    pub hp: i32,
    pub travel: bool,
}
pub(crate) fn advance<S: State>(
    time: Res<Time>,
    mut actors: Query<(&Tape<S>, &mut View, &mut Feedback)>,
) {
    for (t, mut v, mut fx) in &mut actors {
        let node = &t.nodes[v.node];
        let r = &node.state.run;
        if fx.revision != v.revision {
            let last = fx.node;
            fx.revision = v.revision;
            fx.node = v.node;
            fx.age = 0.;
            fx.path.clear();
            v.pose = None;
            if last != v.node
                && last == node.parent
                && (v.page == Page::Play || v.page == Page::Time && v.playing)
            {
                let origin = &t.nodes[last].state.run;
                fx.delta = r.hero.hp - origin.hero.hp;
                fx.travel = origin.floor != r.floor;
                if !fx.travel {
                    fx.path.push(origin.pos);
                    fx.path.extend(
                        node.trace
                            .iter()
                            .filter(|e| e.walk && e.floor == r.floor)
                            .map(|e| e.at),
                    );
                }
                if fx.path.last() != Some(&r.pos) {
                    fx.path.push(r.pos)
                }
            }
        }
        fx.age += time.delta_secs();
        if fx.age > 2.6 && !v.notice.is_empty() {
            v.notice.clear()
        }
        if fx.path.is_empty() {
            continue;
        }
        let dt = fx.age
            * if v.page == Page::Time {
                v.speed.max(1.)
            } else {
                1.
            };
        let steps = fx.path.len() - 1;
        let duration = (steps as f32 * 0.069).min(0.33);
        let local = dt - duration;
        if local > 0.32 || local >= 0. && v.cue == "step" {
            v.pose = None;
            fx.path.clear();
            continue;
        }
        let f = (dt / duration.max(0.001)).min(1.) * steps as f32;
        let i = f as usize;
        v.pose = Some(Pose {
            from: fx.path[i],
            to: fx.path[(i + 1).min(steps)],
            blend: f.fract(),
            burst: local / 0.32,
            hp: fx.delta,
            travel: fx.travel,
        });
    }
}
