use crate::{project::Mission, style::Trial, survey};
use explorer::{Finding, Report, Route};
use mota_sim::Action;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub fn write(path: &Path, text: &str) -> Result<(), String> {
    let parent = path.parent().ok_or("没有输出目录")?;
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::create_dir_all(parent)
        .and_then(|_| fs::write(&tmp, text))
        .and_then(|_| fs::rename(tmp, path))
        .map_err(|e| e.to_string())
}
/// Check an actual route from scratch through ordinary mission turns.
pub fn verify(m: &Mission, r: &Route<Action>, goal: bool) -> Result<String, String> {
    let mut t = m.initial();
    let mut q = Trial::new(t.state().clone());
    for a in &r.actions {
        q = q.advance(m, *a)?;
        t.push(*a, q.s.clone());
    }
    if goal != m.won(&q.s)
        || (if goal { q.outcome(m) } else { q.bits }) != r.behavior
        || survey::metrics(m, &q.s) != r.metrics
    {
        return Err("报告与重演不符".into());
    }
    let text = t.encode(&m.signature, true)?;
    let mut restored = m.decode(&text)?;
    restored.seek(restored.total());
    if restored.state() != t.state() {
        return Err("录像终点与原始轨迹不符".into());
    }
    Ok(text)
}
pub fn route<'a>(r: &'a Report<Action>, tab: usize, n: usize) -> Option<&'a Route<Action>> {
    match tab {
        0 => r.frontier.get(n),
        1 => r.diverse.get(n),
        _ => r.examples.get(n).map(|x| &x.route),
    }
}
pub fn file(tab: usize, n: usize) -> String {
    format!("{}-{:03}.mtr", ["front", "style", "case"][tab], n + 1)
}
pub fn save(m: &Mission, r: &Report<Action>, root: &Path) -> Result<PathBuf, String> {
    // A short run must not replace half the replays of an older, larger run.
    // Index by content so repeating the same survey reuses the same files.
    let base = root.join(&m.id);
    let report = serde_json::to_vec(r).map_err(|e| e.to_string())?;
    let stamp = m
        .signature
        .bytes()
        .chain(report)
        .fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
    let set = format!("set-{stamp:016x}");
    let dir = base.join(&set);
    let mut index = vec![];
    for (tab, count) in [r.frontier.len(), r.diverse.len(), r.examples.len()]
        .into_iter()
        .enumerate()
    {
        for i in 0..count {
            if tab == 2 && r.examples[i].kind == Finding::Violation {
                continue;
            }
            let text = verify(m, route(r, tab, i).unwrap(), tab != 2)?;
            let name = file(tab, i);
            write(&dir.join(&name), &text)?;
            index.push(format!("{set}/{name}"));
        }
    }
    // Only publish the new index once every replay has been verified and written.
    let body = serde_json::json!({
        "signature":m.signature, "set":set, "replays":index,
        "axes":["negative_turns","hp","gold","quiet","extra"], "report":r
    });
    write(&base.join("report.json"), &body.to_string())?;
    Ok(dir)
}
