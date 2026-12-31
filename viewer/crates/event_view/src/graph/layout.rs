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
    pub bypass_x: Vec<f32>,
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
        let mut counts = vec![0; rows];
        let mut widths = vec![0.; rows];
        let mut heights = vec![ROW; rows];
        let mut left = vec![0.; rows];
        let mut right = vec![0.; rows];
        let mut points = Vec::with_capacity(levels.len());
        for (node, &level) in entry.nodes.iter().zip(&levels) {
            counts[level] += 1;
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
        for (i, &level) in levels.iter().enumerate() {
            let node = &entry.nodes[i];
            // 较短的并行分支先结束时，另一支保留原来的列，直到汇合。
            if counts[level] == 1
                && node.links.is_empty()
                && let Some(parent) = node.guard
            {
                points[i].x = points[parent].x;
            } else {
                points[i].x -= (widths[level] + left[level] - right[level] - 64.) * 0.5;
            }
            points[i].y = offsets[level];
        }
        let end = Vec2::new(0., y - 24.);
        let exits = exits
            .into_iter()
            .enumerate()
            .filter_map(|(i, end)| end.then_some(i))
            .collect();
        let mut min = 0_f32;
        let mut max = 0_f32;
        // 从内向外计算分支占用的宽度，让外层的绕线经过整个子流程右侧。
        let mut edges: Vec<_> = points.iter().map(|p| p.x + WIDTH * 0.5).collect();
        let mut bypass_x = vec![0.; points.len()];
        for (i, node) in entry.nodes.iter().enumerate().rev() {
            let links = if node.links.is_empty() {
                0.
            } else {
                LINK_WIDTH + LINK_GAP
            };
            min = min.min(points[i].x - WIDTH * 0.5 - links);
            if node.kind == Kind::Check {
                bypass_x[i] = edges[i] + 57.;
                edges[i] += 84.;
            }
            if let Some(parent) = node.guard {
                edges[parent] = edges[parent].max(edges[i]);
            }
            max = max.max(edges[i]);
        }
        let width = max - min;
        let center = Vec2::new((min + max) * 0.5, end.y * 0.5 - 12.);
        Self {
            points,
            end,
            extent: Vec2::new(width, end.y + 100.),
            center,
            exits,
            bypass_x,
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
