use bevy::prelude::*;
use viewer_event_catalog::{Entry, Kind};

pub(super) const WIDTH: f32 = 248.;
const ROW: f32 = 144.;
pub(super) const LINK_WIDTH: f32 = 192.;
pub(super) const LINK_GAP: f32 = 34.;
pub(super) const LINK_PITCH: f32 = 64.;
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
    pub center: Vec2,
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
        // 同一行的并行步骤为自己的后续入口、条件绕线留出空间。
        let mut widths = vec![0.; rows];
        let mut heights = vec![ROW; rows];
        let mut left = vec![0.; rows];
        let mut right = vec![0.; rows];
        let mut points = Vec::with_capacity(levels.len());
        for (node, &level) in entry.nodes.iter().zip(&levels) {
            if !node.links.is_empty() {
                if widths[level] == 0. {
                    left[level] = LINK_WIDTH + LINK_GAP;
                }
                widths[level] += LINK_WIDTH + LINK_GAP;
                heights[level] = heights[level].max(node.links.len() as f32 * LINK_PITCH + 68.);
            }
            points.push(Vec2::new(widths[level] + WIDTH * 0.5, 0.));
            right[level] = if node.kind == Kind::Check { 84. } else { 0. };
            widths[level] += WIDTH + right[level] + 64.;
        }
        let mut y = 0.;
        let offsets: Vec<_> = heights
            .iter()
            .map(|height| {
                let current = y;
                y += height;
                current
            })
            .collect();
        for (point, &level) in points.iter_mut().zip(&levels) {
            point.x -= (widths[level] + left[level] - right[level] - 64.) * 0.5;
            point.y = offsets[level];
        }
        let end = Vec2::new(0., y - 24.);
        let exits = exits
            .into_iter()
            .enumerate()
            .filter_map(|(i, end)| end.then_some(i))
            .collect();
        let mut min = 0_f32;
        let mut max = 0_f32;
        for i in 0..rows {
            let half = (widths[i] - left[i] - right[i] - 64.) * 0.5;
            min = min.min(-half - left[i]);
            max = max.max(half + right[i]);
        }
        let width = max - min;
        let center = Vec2::new((min + max) * 0.5, end.y * 0.5 - 12.);
        Self {
            points,
            end,
            extent: Vec2::new(width, end.y + 100.),
            center,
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
