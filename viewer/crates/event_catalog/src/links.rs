use crate::{Entry, origin};
use bevy::prelude::Result;
use mota_event::{FlowInfo, Predicate, Step};
use mota_map_index::{InstanceHandle, MapIndex};
use std::{
    any::TypeId,
    collections::{HashMap, HashSet, VecDeque},
};

type Message = (TypeId, Option<InstanceHandle>);

// 对于来源已知的消息，可以确定哪些分支不可能成立。背包等运行时条件保留全部可能性。
fn forward(
    queue: &mut VecDeque<Message>,
    source: Option<InstanceHandle>,
    step: &Step,
    flow: &FlowInfo,
    index: &MapIndex,
) -> Result {
    if step.emits.is_empty() {
        return Ok(());
    }
    let guard = Predicate::All(origin::guards(step, &flow.steps));
    if source.is_some_and(|id| origin::possible(&guard, id, index) == Some(false)) {
        return Ok(());
    }
    for link in &step.emits {
        if let Some(target) = link.source {
            queue.extend(
                target
                    .resolve(index)?
                    .iter()
                    .map(|&id| (link.event, Some(id))),
            );
        } else if let Some(id) = source {
            queue.push_back((link.event, Some(id)));
        } else {
            let matches = origin::targets(&guard, index)?;
            if matches.is_empty() {
                queue.push_back((link.event, None));
            } else {
                queue.extend(matches.into_iter().map(|id| (link.event, Some(id))));
            }
        }
    }
    Ok(())
}

// 入口变化时继续传播新来源。每个事件和实例的组合只处理一次，允许剧情循环。
pub(super) fn connect(
    flows: &[FlowInfo],
    index: &MapIndex,
    entries: &mut HashMap<TypeId, Entry>,
) -> Result {
    let lookup: HashMap<_, _> = flows.iter().map(|flow| (flow.id, flow)).collect();
    let mut starts = VecDeque::new();
    let mut unknown = Vec::new();
    for flow in flows {
        if let Some(entry) = entries.get(&flow.id) {
            if entry.nodes[0].objects.is_empty() {
                unknown.push(flow.id);
            } else {
                starts.extend(entry.nodes[0].objects.iter().map(|&id| (flow.id, Some(id))));
            }
        }
    }
    let mut visited = HashSet::new();
    let mut unknown = unknown.into_iter();
    // 先让已知的来源沿流程传递，避免将尚未收到来源的中间事件误判为任意对象都可触发。
    while let Some((start, source)) = starts.pop_front().or_else(|| {
        unknown
            .by_ref()
            .find(|id| entries[id].nodes[0].objects.is_empty())
            .map(|id| (id, None))
    }) {
        if !visited.insert((start, source)) {
            continue;
        }
        let flow = lookup[&start];
        for (i, step) in flow.steps.iter().enumerate() {
            let mut queue = VecDeque::new();
            forward(&mut queue, source, step, flow, index)?;
            let mut seen = HashSet::new();
            let mut links = vec![];
            while let Some((event, object)) = queue.pop_front() {
                if !seen.insert((event, object)) {
                    continue;
                }
                if let Some(entry) = entries.get_mut(&event) {
                    links.push(event);
                    if let Some(id) = object
                        && !entry.nodes[0].objects.contains(&id)
                    {
                        entry.nodes[0].objects.push(id);
                        starts.push_back((event, Some(id)));
                    }
                } else if let Some(hidden) = lookup.get(&event) {
                    for branch in &hidden.steps {
                        forward(&mut queue, object, branch, hidden, index)?;
                    }
                }
            }
            if let Some(from) = entries.get_mut(&start) {
                for event in links {
                    if !from.nodes[i + 1].links.contains(&event) {
                        from.nodes[i + 1].links.push(event);
                    }
                }
            }
        }
    }
    Ok(())
}
