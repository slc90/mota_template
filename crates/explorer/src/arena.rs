//! Shared route prefixes and live nondominated labels for each comparison class.
use crate::{Domain, Evaluation, Route};
use std::collections::HashMap;

pub(crate) struct Node<D: Domain> {
    pub state: D::State,
    pub depth: u32,
    pub pending: bool,
    parent: Option<(usize, D::Action)>,
}

pub(crate) struct Arena<D: Domain> {
    pub nodes: Vec<Node<D>>,
    groups: HashMap<(D::Key, u64), Vec<usize>>,
}

pub(crate) enum Admission {
    Duplicate(usize),
    Dominated(usize),
    Accepted { id: usize, superseded: usize },
}

impl<D: Domain> Arena<D> {
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            groups: HashMap::new(),
        }
    }

    pub fn admit(
        &mut self,
        domain: &D,
        state: D::State,
        depth: u32,
        behavior: u64,
        parent: Option<(usize, &D::Action)>,
    ) -> Admission {
        let group = self
            .groups
            .entry((domain.key(&state), behavior))
            .or_default();
        let nodes = &mut self.nodes;
        for &i in group.iter() {
            let old = &nodes[i];
            if old.depth <= depth {
                if old.state == state {
                    return Admission::Duplicate(i);
                }
                if domain.dominates(&old.state, &state) {
                    return Admission::Dominated(i);
                }
            }
        }
        let before = group.len();
        group.retain(|&i| {
            let old = &mut nodes[i];
            if depth <= old.depth && (state == old.state || domain.dominates(&state, &old.state)) {
                // Keep route ancestry valid, but invalidate all stale heap tickets.
                old.pending = false;
                false
            } else {
                true
            }
        });
        let superseded = before - group.len();
        let id = nodes.len();
        nodes.push(Node {
            state,
            depth,
            pending: true,
            parent: parent.map(|(id, a)| (id, a.clone())),
        });
        group.push(id);
        Admission::Accepted { id, superseded }
    }

    pub fn repeats(&self, mut id: usize, target: usize) -> Option<u32> {
        let depth = self.nodes[target].depth;
        while self.nodes[id].depth > depth {
            id = self.nodes[id].parent.as_ref()?.0;
        }
        (id == target).then_some(depth)
    }

    pub fn route(
        &self,
        mut id: usize,
        tail: Option<&D::Action>,
        eval: &Evaluation,
    ) -> Route<D::Action> {
        let mut actions =
            Vec::with_capacity(self.nodes[id].depth as usize + usize::from(tail.is_some()));
        if let Some(action) = tail {
            actions.push(action.clone());
        }
        while let Some((parent, action)) = &self.nodes[id].parent {
            actions.push(action.clone());
            id = *parent;
        }
        actions.reverse();
        Route {
            actions,
            metrics: eval.metrics.clone(),
            behavior: eval.behavior,
        }
    }
}
