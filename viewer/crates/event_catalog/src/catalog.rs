use crate::origin;
use bevy::prelude::*;
use mota_event::{FlowInfo, Operation, Step};
use mota_map_index::{InstanceHandle, MapIndex};
use std::{any::TypeId, collections::HashMap};

/// 打开一张事件流程图，0 为入口，其余为步骤在图中的索引。
#[derive(Event, Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShowEvent {
    /// 可见事件的消息类型。
    pub event: TypeId,
    /// 初始选中节点。
    pub node: usize,
}

/// 从事件详情定位到地图实例。
#[derive(Event, Component, Clone, Copy)]
pub struct ShowObject(pub InstanceHandle);

/// 控制节点外观与交互。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// 事件入口。
    Entry,
    /// 条件分支。
    Check,
    /// 执行步骤。
    Action,
    /// 等待信号。
    Wait,
}

/// 当前流程中的节点，依赖和分支都以本流程的节点下标定位。
pub struct Node {
    /// 显示名称。
    pub title: String,
    /// 发言节点附带的语音。
    pub voice: Option<mota_audio::EmbeddedAudio>,
    /// 节点语义。
    pub kind: Kind,
    /// 直接前驱。
    pub after: Vec<usize>,
    /// 支配此步的最近判定。
    pub guard: Option<usize>,
    /// 制作者写的条件说明或入口的触发方式。
    pub details: Vec<String>,
    /// 来源或受影响的实例。
    pub objects: Vec<InstanceHandle>,
    /// 可直接打开的后续事件。
    pub links: Vec<TypeId>,
}

/// 同一事件在所有分组中共享的完整流程。
pub struct Entry {
    /// 标记的事件名称。
    pub title: &'static str,
    /// 入口与全部步骤。
    pub nodes: Vec<Node>,
}

/// 以消息类型和地图实例为索引的事件查看数据。
#[derive(Resource, Default)]
pub struct EventCatalog {
    /// 按首次声明排序的分组与组内事件。
    pub groups: Vec<(&'static str, Vec<TypeId>)>,
    entries: HashMap<TypeId, Entry>,
    by_object: HashMap<InstanceHandle, Vec<ShowEvent>>,
}
impl EventCatalog {
    /// 建立完整目录后再筛选可见入口，保留隐藏事件触发机关时的来源条件。
    pub fn new(flows: Vec<FlowInfo>, index: &MapIndex) -> Result<Self> {
        let mut result = Self::default();
        for flow in &flows {
            flow.validate(index)?;
            let Some(title) = flow.title else { continue };
            let mut nodes = vec![Node {
                title: title.into(),
                voice: None,
                kind: Kind::Entry,
                after: vec![],
                guard: None,
                details: vec![],
                objects: vec![],
                links: vec![],
            }];
            for step in &flow.steps {
                nodes.push(
                    convert(step, index)
                        .map_err(|e| format!("事件「{title}」的「{}」：{e}", step.label))?,
                );
            }
            result.entries.insert(flow.id, Entry { title, nodes });
            for &group in &flow.groups {
                if !result.groups.iter().any(|(name, _)| *name == group) {
                    result.groups.push((group, vec![]))
                }
                if let Some((_, ids)) = result.groups.iter_mut().find(|(name, _)| *name == group)
                    && !ids.contains(&flow.id)
                {
                    ids.push(flow.id);
                }
            }
        }
        for flow in &flows {
            for step in &flow.steps {
                for link in &step.emits {
                    let Some(dest) = result.entries.get_mut(&link.event) else {
                        continue;
                    };
                    origin::append(
                        &mut dest.nodes[0],
                        flow.title,
                        origin::guards(step, &flow.steps),
                        link.source,
                        index,
                    )?;
                }
            }
        }
        crate::links::connect(&flows, index, &mut result.entries)?;
        for flow in &flows {
            let Some(entry) = result.entries.get(&flow.id) else {
                continue;
            };
            for (node, data) in entry.nodes.iter().enumerate() {
                if !matches!(data.kind, Kind::Entry | Kind::Action) {
                    continue;
                }
                for &id in &data.objects {
                    result.by_object.entry(id).or_default().push(ShowEvent {
                        event: flow.id,
                        node,
                    });
                }
            }
        }
        Ok(result)
    }

    /// 按类型查找可见事件，含未分组的事件。
    pub fn get(&self, id: TypeId) -> Option<&Entry> {
        self.entries.get(&id)
    }
    /// 一个实例可以同时是触发来源和行为目标。
    pub fn related(&self, id: InstanceHandle) -> &[ShowEvent] {
        self.by_object.get(&id).map_or(&[], Vec::as_slice)
    }
}

fn convert(step: &Step, index: &MapIndex) -> Result<Node> {
    let (kind, objects) = match &step.operation {
        Operation::Check(p) => (Kind::Check, origin::targets(p, index)?),
        Operation::Wait(p) => (Kind::Wait, origin::targets(p, index)?),
        Operation::Act => {
            let mut objects = vec![];
            for target in &step.targets {
                objects.extend_from_slice(target.resolve(index)?);
            }
            (Kind::Action, objects)
        }
    };
    Ok(Node {
        title: step.label.clone(),
        voice: step.voice,
        kind,
        details: step.explanation.iter().cloned().collect(),
        objects,
        after: if step.after.is_empty() {
            vec![0]
        } else {
            step.after.iter().map(|p| p + 1).collect()
        },
        guard: step.guard.map(|g| g + 1),
        links: vec![],
    })
}
