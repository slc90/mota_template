use bevy::prelude::*;
use viewer_event_catalog::{Entry, Kind};

pub(super) const WIDTH: f32 = 248.;
pub(super) const ROW: f32 = 144.;
pub(super) fn height(kind: Kind) -> f32 {
    match kind {
        Kind::Check => 108.,
        _ => 78.,
    }
}

pub(super) struct Layout {
    pub points: Vec<Vec2>,
    pub end: Vec2,
    pub extent: Vec2,
    pub exits: Vec<usize>,
}
impl Layout {
    pub fn build(entry: &Entry) -> Self {
        let mut levels = vec![0; entry.nodes.len()];
        let mut exits = vec![true; entry.nodes.len()];
        for (i, node) in entry.nodes.iter().enumerate() {
            for &p in &node.after {
                levels[i] = levels[i].max(levels[p] + 1);
                exits[p] = false;
            }
        }
        let rows = levels.iter().max().copied().unwrap_or(0) + 1;
        let mut counts = vec![0; rows];
        for &level in &levels {
            counts[level] += 1;
        }
        let mut used = vec![0; rows];
        let width = counts.iter().max().copied().unwrap_or(1) as f32 * (WIDTH + 64.);
        let points = levels
            .into_iter()
            .map(|level| {
                let x = (used[level] as f32 - (counts[level] - 1) as f32 * 0.5) * (WIDTH + 64.);
                used[level] += 1;
                Vec2::new(x, level as f32 * ROW)
            })
            .collect::<Vec<_>>();
        let end = Vec2::new(0., rows as f32 * ROW - 24.);
        let exits = exits
            .into_iter()
            .enumerate()
            .filter_map(|(i, end)| end.then_some(i))
            .collect();
        let extra = if entry.nodes.iter().any(|n| !n.links.is_empty()) {
            430.
        } else if entry.nodes.iter().any(|n| n.kind == Kind::Check) {
            140.
        } else {
            0.
        };
        Self {
            points,
            end,
            extent: Vec2::new(width + extra, end.y + 132.),
            exits,
        }
    }

    // 条件失败绕过受它控制的全部步骤，沿依赖关系寻找第一个组外节点。
    pub fn bypass(&self, entry: &Entry, id: usize) -> Vec2 {
        let mut controlled = vec![false; entry.nodes.len()];
        controlled[id] = true;
        for (i, node) in entry.nodes.iter().enumerate().skip(id + 1) {
            if node.guard.is_some_and(|g| controlled[g]) {
                controlled[i] = true
            } else if node.after.iter().any(|&p| controlled[p]) {
                return self.points[i] - Vec2::Y * height(node.kind) * 0.5;
            }
        }
        self.end - Vec2::Y * 16.
    }
}
