//! Branching history for deterministic actions. Snapshots stay in memory only.
//! The JSON format is not compatible with legacy `.mtr` recordings.

use serde::{Deserialize, Serialize, de::DeserializeOwned};

const VERSION: u32 = 1;
const MAX_BYTES: usize = 1024 * 1024;
/// Existing projects retain the original 8K node limit. A longer adventure can
/// opt into a different snapshot budget without changing its file format.
pub type Chronicle<S, A> = BoundedChronicle<S, A, 8192>;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Record<A> {
    version: u32,
    signature: String,
    branch: usize,
    step: usize,
    // Root is implicit. Pair i creates node i+1 from (parent ID, action).
    nodes: Vec<(usize, A)>,
}

#[derive(Clone, Debug)]
struct Node<S, A> {
    state: S,
    parent: usize,
    action: Option<A>,
    children: Vec<usize>,
    // First branch through this node. Extending a leaf keeps its slot.
    slot: usize,
}

/// `path` includes both root and selected leaf, even after undo.
#[derive(Clone, Debug)]
pub struct BoundedChronicle<S, A, const MAX_ACTIONS: usize> {
    nodes: Vec<Node<S, A>>,
    leaves: Vec<usize>,
    path: Vec<usize>,
    branch: usize,
    step: usize,
}

impl<S: Clone, A: Clone + Serialize + DeserializeOwned + Eq, const MAX_ACTIONS: usize>
    BoundedChronicle<S, A, MAX_ACTIONS>
{
    pub fn new(initial: S) -> Self {
        let root = Node {
            state: initial,
            parent: 0,
            action: None,
            children: vec![],
            slot: 0,
        };
        Self {
            nodes: vec![root],
            leaves: vec![0],
            path: vec![0],
            branch: 0,
            step: 0,
        }
    }

    pub fn state(&self) -> &S {
        &self.nodes[self.path[self.step]].state
    }

    fn child(&self, parent: usize, action: &A) -> Option<usize> {
        self.nodes[parent]
            .children
            .iter()
            .copied()
            .find(|&i| self.nodes[i].action.as_ref() == Some(action))
    }

    fn append(&mut self, parent: usize, action: A, state: S) -> usize {
        let id = self.nodes.len();
        let from = &mut self.nodes[parent];
        let slot = if from.children.is_empty() {
            self.leaves[from.slot] = id;
            from.slot
        } else {
            self.leaves.push(id);
            self.leaves.len() - 1
        };
        from.children.push(id);
        self.nodes.push(Node {
            state,
            parent,
            action: Some(action),
            children: vec![],
            slot,
        });
        slot
    }

    /// Do not accept a new edge that could no longer be saved. Existing edges
    /// remain navigable even at the limit.
    pub fn try_push(&mut self, action: A, after: S) -> Result<(), String> {
        if self.nodes.len() > MAX_ACTIONS && self.child(self.path[self.step], &action).is_none() {
            return Err("记录已满，请导出当前分支后重开".into());
        }
        self.push(action, after);
        Ok(())
    }

    /// Supply the result of a legal action. Repeating an edge reuses its snapshot.
    pub fn push(&mut self, action: A, after: S) {
        let parent = self.path[self.step];
        if let Some(id) = self.child(parent, &action) {
            if self.path.get(self.step + 1) != Some(&id) {
                self.switch(self.nodes[id].slot);
            }
        } else {
            self.branch = self.append(parent, action, after);
            self.path.truncate(self.step + 1);
            self.path.push(self.leaves[self.branch]);
        }
        self.step += 1;
    }

    pub fn undo(&mut self) -> bool {
        if self.step == 0 {
            return false;
        }
        self.step -= 1;
        true
    }

    pub fn step(&self) -> usize {
        self.step
    }
    pub fn total(&self) -> usize {
        self.path.len() - 1
    }
    pub fn branch(&self) -> usize {
        self.branch
    }
    pub fn branches(&self) -> usize {
        self.leaves.len()
    }

    pub fn seek(&mut self, step: usize) {
        self.step = step.min(self.total());
    }

    /// Invalid indices are ignored. Preserve depth up to the new leaf.
    pub fn switch(&mut self, index: usize) {
        let Some(&leaf) = self.leaves.get(index) else {
            return;
        };
        self.branch = index;
        self.path.clear();
        let mut id = leaf;
        while id != 0 {
            self.path.push(id);
            id = self.nodes[id].parent;
        }
        self.path.push(0);
        self.path.reverse();
        self.seek(self.step);
    }

    pub fn past(&self) -> Vec<A> {
        self.path[..=self.step]
            .iter()
            .filter_map(|&id| self.nodes[id].action.clone())
            .collect()
    }

    /// Preview the next input on the selected branch without moving the cursor.
    pub fn next_action(&self) -> Option<&A> {
        self.nodes[*self.path.get(self.step + 1)?].action.as_ref()
    }

    pub fn previous(&self) -> Option<(&S, &A)> {
        let node = &self.nodes[self.path[self.step]];
        Some((&self.nodes[node.parent].state, node.action.as_ref()?))
    }

    /// Single exports the entire selected path, rewound. Otherwise keep all branches.
    pub fn encode(&self, signature: &str, single: bool) -> Result<String, String> {
        let count = if single {
            self.total()
        } else {
            self.nodes.len() - 1
        };
        if count > MAX_ACTIONS || signature.len() > MAX_BYTES {
            return Err("记录超出容量限制".into());
        }
        let mut nodes = Vec::with_capacity(count);
        for i in 1..=count {
            let node = &self.nodes[if single { self.path[i] } else { i }];
            let parent = if single { i - 1 } else { node.parent };
            nodes.push((parent, node.action.as_ref().ok_or("缺少动作")?));
        }
        let record = Record {
            version: VERSION,
            signature: signature.into(),
            branch: if single { 0 } else { self.branch },
            step: if single { 0 } else { self.step },
            nodes,
        };
        let text = serde_json::to_string(&record).map_err(|e| e.to_string())?;
        if text.len() > MAX_BYTES {
            return Err("记录文件过大".into());
        }
        Ok(text)
    }

    /// Replay every edge from its actual parent. Strictly earlier parents rule out cycles.
    pub fn decode(
        initial: S,
        signature: &str,
        text: &str,
        mut advance: impl FnMut(&S, &A) -> Result<S, String>,
    ) -> Result<Self, String> {
        if text.len() > MAX_BYTES {
            return Err("记录文件过大".into());
        }
        let record: Record<A> = serde_json::from_str(text).map_err(|e| e.to_string())?;
        if record.version != VERSION {
            return Err("记录版本不兼容".into());
        }
        if record.signature != signature {
            return Err("规则指纹不匹配".into());
        }
        if record.nodes.len() > MAX_ACTIONS {
            return Err("记录节点过多".into());
        }
        let mut tree = Self::new(initial);
        for (parent, action) in record.nodes {
            let id = tree.nodes.len();
            if parent >= id || tree.child(parent, &action).is_some() {
                return Err(format!("节点 {id} 的父节点无效或动作重复"));
            }
            let state = advance(&tree.nodes[parent].state, &action)
                .map_err(|e| format!("节点 {id} 的动作无效：{e}"))?;
            tree.append(parent, action, state);
        }
        if record.branch >= tree.branches() {
            return Err("记录分支越界".into());
        }
        tree.switch(record.branch);
        if record.step > tree.total() {
            return Err("记录步数越界".into());
        }
        tree.seek(record.step);
        Ok(tree)
    }
}
