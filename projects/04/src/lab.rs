//! Route research desk. Only the worker searches, verifies and writes files.
mod pair;
use crate::{archive, desk, project::Book, style, survey};
use bevy::prelude::Resource;
use explorer::{Finding, Report, Stop};
use mota::{canvas::Desktop, paint::Art};
use mota_sim::Action;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    thread::{self, JoinHandle},
};

struct Results {
    report: Report<Action>,
    saved: Result<PathBuf, String>,
}

#[derive(Resource)]
pub struct Lab {
    pub view: desk::Desk,
    pub replay: Option<PathBuf>,
    pub(crate) duet: Option<crate::duet::Duet>,
    book: Arc<Book>,
    worker: Option<JoinHandle<Results>>,
    results: Option<Results>,
    quit: bool,
}

fn limits(index: usize) -> String {
    let b = survey::limits(index);
    format!(
        "上限：展开 {}  转移 {}  状态 {}  深度 {}",
        b.max_expansions, b.max_steps, b.max_states, b.max_depth
    )
}

impl Lab {
    pub fn new(book: Arc<Book>) -> Self {
        let budget = 1;
        let view = desk::Desk {
            scenes: std::array::from_fn(|i| book.scenes[i].data.name.clone()),
            budgets: ["快速", "标准", "深入"].map(String::from),
            budget,
            limits: limits(budget),
            ..Default::default()
        };
        Self {
            view,
            book,
            replay: None,
            duet: None,
            worker: None,
            results: None,
            quit: false,
        }
    }

    fn reset(&mut self) {
        self.replay = None;
        self.view.pin = None;
        self.duet = None;
        self.results = None;
        let v = &mut self.view;
        v.limits = limits(v.budget);
        v.stop.clear();
        v.stats.clear();
        v.notice.clear();
        v.rows.clear();
        v.selected = 0;
        v.counts = [0; 3];
    }

    fn search(&mut self) {
        // A new survey may change row order and invalidate the pinned comparison.
        self.reset();
        let book = Arc::clone(&self.book);
        let (scene, budget) = (self.view.scene, self.view.budget);
        let worker = thread::Builder::new().name("survey".into()).spawn(move || {
            let m = &book.scenes[scene];
            let report = survey::run(m, survey::limits(budget));
            let saved = archive::save(m, &report, &book.home.join("explorations"))
                .and_then(|dir| std::path::absolute(dir).map_err(|e| e.to_string()));
            Results { report, saved }
        });
        match worker {
            Ok(handle) => {
                self.worker = Some(handle);
                self.view.busy = true;
            }
            Err(e) => self.view.notice = format!("无法启动搜索：{e}"),
        }
    }

    fn show(&mut self, results: Results) {
        let r = &results.report;
        let s = &r.stats;
        let v = &mut self.view;
        v.counts = [r.frontier.len(), r.diverse.len(), r.examples.len()];
        v.stop = match s.stop {
            Stop::Mixed => "分轮达限",
            Stop::QueueEmpty => "队列已空",
            Stop::ExpansionBudget => "展开上限",
            Stop::StepBudget => "转移上限",
            Stop::StateBudget => "状态上限",
            Stop::GoalBudget => "目标收录上限",
        }
        .into();
        v.stats = format!(
            "展开 {}  转移 {}  状态 {}  到达 {}  异常 {}",
            s.expansions, s.steps, s.states, s.goals, s.violations
        );
        v.notice = match &results.saved {
            Err(e) => format!("验证或保存失败，无法播放：{e}"),
            Ok(_) if s.violations > 0 => {
                format!("发现 {} 次规则异常，请查看可疑证据。", s.violations)
            }
            Ok(_) => format!(
                "报告与录像已保存至 explorations/{}/",
                self.book.scenes[v.scene].id
            ),
        };
        let tab = v.tab;
        self.results = Some(results);
        self.tab(tab);
    }

    fn tab(&mut self, tab: usize) {
        let v = &mut self.view;
        v.tab = tab;
        v.selected = 0;
        v.rows.clear();
        let Some(results) = &self.results else { return };
        let r = &results.report;
        let brief = &self.book.scenes[v.scene].data;
        for n in 0..v.counts[tab] {
            let route = archive::route(r, tab, n).expect("count from report");
            let [turn, hp, gold, quiet, extra] = route.metrics[..] else {
                v.notice = "报告中的指标数量有误".into();
                v.rows.clear();
                return;
            };
            let mut playable = results.saved.is_ok();
            let (title, detail) = if tab == 2 {
                let e = &r.examples[n];
                let title = match e.kind {
                    Finding::Irreversible => "目标已错过",
                    Finding::Cycle => "状态循环",
                    Finding::SuspectedCycle => "疑似绕圈",
                    Finding::SuspectedDeadEnd => "只能回头",
                    Finding::NoActions => "无合法动作",
                    Finding::Violation => {
                        playable = false;
                        "规则异常"
                    }
                };
                (title.into(), e.detail.clone())
            } else {
                let kind = if tab == 0 { "前沿" } else { "策略" };
                let status = if extra == 1 { "已完成" } else { "未完成" };
                (
                    format!("{kind} {:03}", n + 1),
                    format!(
                        "目标：{}\n额外任务（{status}）：{}\n标签按实际通行和达标方式归类。",
                        brief.goal, brief.bonus
                    ),
                )
            };
            v.rows.push(desk::Row {
                title,
                metrics: [-turn, hp, gold, quiet, extra],
                tags: style::tags(route.behavior),
                detail,
                playable,
            });
        }
    }

    fn play(&mut self) {
        let v = &self.view;
        if v.rows.get(v.selected).is_some_and(|r| r.playable)
            && let Some(dir) = self.results.as_ref().and_then(|r| r.saved.as_ref().ok())
        {
            self.replay = Some(dir.join(archive::file(v.tab, v.selected)));
        }
    }
}

impl Desktop for Lab {
    fn draw(&self, a: &mut Art, tick: usize) {
        desk::draw(a, &self.view, tick);
    }

    fn input(&mut self, cmd: &str) {
        let v = &mut self.view;
        let tab = v.tab;
        let last = v.rows.len().saturating_sub(1);
        match cmd {
            "desk:back" | "back" | "quit" => self.quit = true,
            "tab" => self.tab((tab + 1) % 3),
            "desk:pair" | "time" if !v.busy => self.pair(),
            "desk:search" if !v.busy => self.search(),
            "desk:play" | "ok" if !v.busy => self.play(),
            "up" => v.selected = v.selected.saturating_sub(1),
            "down" => v.selected = (v.selected + 1).min(last),
            "prev" => v.selected = v.selected.saturating_sub(desk::PAGE),
            "next" => v.selected = (v.selected + desk::PAGE).min(last),
            _ => {
                let Some((key, raw)) = cmd.rsplit_once(':') else {
                    return;
                };
                let Ok(i) = raw.parse::<usize>() else { return };
                match key {
                    "desk:row" if i < v.rows.len() => v.selected = i,
                    "desk:tab" if i < v.counts.len() => self.tab(i),
                    "desk:scene" if !v.busy && i < v.scenes.len() && i != v.scene => {
                        v.scene = i;
                        self.reset();
                    }
                    "desk:budget" if !v.busy && i < v.budgets.len() && i != v.budget => {
                        v.budget = i;
                        self.reset();
                    }
                    _ => {}
                }
            }
        }
    }

    fn update(&mut self, _: f32) {
        if !self.worker.as_ref().is_some_and(JoinHandle::is_finished) {
            return;
        }
        self.view.busy = false;
        match self.worker.take().unwrap().join() {
            Ok(results) => self.show(results),
            Err(_) => self.view.notice = "搜索线程异常退出，请重新搜索".into(),
        }
    }

    fn music(&self) -> &str {
        ""
    }
    fn cue(&mut self) -> String {
        String::new()
    }
    fn quitting(&self) -> bool {
        self.quit
    }
    fn dropped(&mut self, _: &Path) {}
}
