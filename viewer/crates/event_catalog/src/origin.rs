use super::Node;
use bevy::prelude::*;
use mota_event::{Operation, Predicate, Step, Target};
use mota_map_index::{InstanceHandle, MapIndex};

fn roles(predicate: &Predicate, out: &mut Vec<Target>) {
    match predicate {
        Predicate::Source { role, .. } => out.push(*role),
        Predicate::All(parts) | Predicate::Any(parts) => {
            for part in parts {
                roles(part, out)
            }
        }
        Predicate::Not(_) | Predicate::Test(_) => {}
    }
}

/// 只对能由地图判定的条件求值。背包等动态条件在查看时保持未知。
pub(super) fn possible(
    predicate: &Predicate,
    object: InstanceHandle,
    index: &MapIndex,
) -> Option<bool> {
    match predicate {
        Predicate::Source { role, .. } => Some(index.matching(role.role).contains(&object)),
        Predicate::Not(p) => possible(p, object, index).map(|x| !x),
        Predicate::Test(_) => None,
        Predicate::All(parts) | Predicate::Any(parts) => {
            let all = matches!(predicate, Predicate::All(_));
            let mut result = Some(all);
            for part in parts {
                match possible(part, object, index) {
                    Some(v) if v != all => return Some(v),
                    None => result = None,
                    _ => {}
                }
            }
            result
        }
    }
}

pub(super) fn targets(p: &Predicate, index: &MapIndex) -> Result<Vec<InstanceHandle>> {
    let mut selected = vec![];
    roles(p, &mut selected);
    let mut objects = vec![];
    for role in selected {
        for &id in role.resolve(index)? {
            if possible(p, id, index) != Some(false) && !objects.contains(&id) {
                objects.push(id)
            }
        }
    }
    Ok(objects)
}

pub(super) fn guards(step: &Step, steps: &[Step]) -> Vec<Predicate> {
    let mut guard = step.guard;
    let mut checks = vec![];
    while let Some(id) = guard {
        if let Operation::Check(p) = &steps[id].operation {
            checks.push(p.clone())
        }
        guard = steps[id].guard;
    }
    checks.reverse();
    checks
}

pub(super) fn append(
    node: &mut Node,
    sender: Option<&str>,
    checks: Vec<Predicate>,
    source: Option<Target>,
    index: &MapIndex,
) -> Result {
    let objects = if let Some(source) = source {
        source.resolve(index)?.to_vec()
    } else {
        targets(&Predicate::All(checks.clone()), index)?
    };
    for id in objects {
        if !node.objects.contains(&id) {
            node.objects.push(id)
        }
    }
    if sender.is_some() || !checks.is_empty() {
        if !node.details.is_empty() {
            node.details.push((0, "或".into()))
        }
        if let Some(title) = sender {
            node.details.push((0, format!("来自「{title}」")));
        }
        for p in checks {
            node.details.extend(p.lines());
        }
    }
    Ok(())
}
