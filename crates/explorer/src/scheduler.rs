//! Deterministic portfolio scheduler. Queue keys, including novelty, freeze at admission.
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

type Ticket = (i64, i64, Reverse<usize>);

#[derive(Default)]
pub(crate) struct Scheduler {
    queues: Vec<BinaryHeap<Ticket>>,
    cursor: usize,
    seen: HashSet<u64>,
}

impl Scheduler {
    pub fn features(&self) -> usize {
        self.seen.len()
    }

    pub fn push(&mut self, id: usize, preferences: &[i64], features: &[u64]) {
        if self.queues.is_empty() {
            self.queues
                .resize_with(preferences.len() + 1, BinaryHeap::new);
        }
        let primary = preferences.first().copied().unwrap_or_default();
        let novelty = features.iter().filter(|&&f| self.seen.insert(f)).count() as i64;
        for (lane, queue) in self.queues.iter_mut().enumerate() {
            let score = preferences.get(lane).copied().unwrap_or(novelty);
            queue.push((score, primary, Reverse(id)));
        }
    }

    // Every pending node has one ticket in every lane. The selected lane alone
    // suffices to detect exhaustion, even when other lanes still have stale tickets.
    pub fn pop(&mut self, pending: impl Fn(usize) -> bool) -> Option<(usize, usize)> {
        let lane = self.cursor;
        let queue = self.queues.get_mut(lane)?;
        while let Some((_, _, Reverse(id))) = queue.pop() {
            if pending(id) {
                self.cursor = (lane + 1) % self.queues.len();
                return Some((id, lane));
            }
        }
        None
    }
}
