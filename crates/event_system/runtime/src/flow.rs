use crate::{
    Action, Condition, ConditionText, Emission, GameEvent, Predicate, Target, runtime::Invocation,
};
use bevy::{ecs::system::StaticSystemParam, prelude::*};
use std::{any::TypeId, marker::PhantomData};

/// 调度中的一个业务步骤。
pub enum Operation {
    /// 一次判定控制整个子流程。
    Check(Predicate),
    /// 等待判定成立后再继续。
    Wait(Predicate),
    /// 执行游戏行为。
    Act,
}

/// 在同一调度中的一次具体使用。
pub struct Step {
    /// 行为或条件的可读描述。
    pub label: String,
    /// 条件较复杂时，在节点详情中补充完整说明。
    pub explanation: Option<String>,
    /// 当前台词可试听的语音。
    pub voice: Option<mota_audio::EmbeddedAudio>,
    /// 步骤语义。
    pub operation: Operation,
    /// 直接前置步骤在流程中的下标。
    pub after: Vec<usize>,
    /// 所属分支最近一层的判定步骤。
    pub guard: Option<usize>,
    /// 受影响对象。
    pub targets: Vec<Target>,
    /// 该步骤可能产生的事件。
    pub emits: Vec<Emission>,
}

/// 由事件装配函数和 Bevy 调度依赖共同生成的只读结构。
pub struct FlowInfo {
    /// 消息类型。
    pub id: TypeId,
    /// 展示名称。无名称的流程只提供触发来源。
    pub title: Option<&'static str>,
    /// 所属查看分组。
    pub groups: Vec<&'static str>,
    /// 声明顺序稳定的步骤。
    pub steps: Vec<Step>,
}

impl FlowInfo {
    /// 在地图目录就绪后检查整份流程，包括隐藏步骤的目标和消息来源。
    pub fn validate(&self, index: &mota_map_index::MapIndex) -> Result {
        for step in &self.steps {
            let sources = step.emits.iter().filter_map(|e| e.source);
            for target in step.targets.iter().copied().chain(sources) {
                target.resolve(index).map_err(|e| {
                    format!(
                        "「{}」的步骤「{}」匹配目标失败：{e}",
                        self.title.unwrap_or("常规事件"),
                        step.label
                    )
                })?;
            }
        }
        Ok(())
    }
}

#[derive(SystemSet, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Slot(pub usize);

/// 以结构化顺序、分支和并行关系装配独立的 Bevy 调度。
pub struct Flow<'a, M: GameEvent> {
    schedule: &'a mut Schedule,
    steps: &'a mut Vec<Step>,
    tail: Vec<usize>,
    guard: Option<usize>,
    marker: PhantomData<M>,
}
impl<'a, M: GameEvent> Flow<'a, M> {
    pub(crate) fn new(schedule: &'a mut Schedule, steps: &'a mut Vec<Step>) -> Self {
        Self {
            schedule,
            steps,
            tail: vec![],
            guard: None,
            marker: PhantomData,
        }
    }

    /// 添加一个系统。静态访问权限由该行为声明的 SystemParam 决定。
    pub fn act<A: Action<M>>(&mut self, action: A) {
        let id = self.steps.len();
        let step = Step {
            label: action.describe(),
            explanation: None,
            voice: action.voice(),
            operation: Operation::Act,
            after: self.tail.clone(),
            guard: self.guard,
            targets: action.targets(),
            emits: action.emits(),
        };
        let system =
            move |run: Res<Invocation<M>>, params: StaticSystemParam<A::Params>| -> Result {
                action.execute(&run.message, params.into_inner())?;
                run.finish(id, true);
                Ok(())
            };
        self.add(step, system);
    }

    /// 子流程共享一次判定，条件不成立时跳过全部子步骤。
    pub fn when<C: Condition<M>>(
        &mut self,
        text: impl Into<ConditionText>,
        condition: C,
        body: impl FnOnce(&mut Self),
    ) {
        let id = self.check(text.into(), condition, false);
        let parent = self.guard.replace(id);
        body(self);
        self.guard = parent;
    }

    /// 仅在等待条件满足后继续，不重复已经完成的步骤。
    pub fn wait<C: Condition<M>>(&mut self, text: impl Into<ConditionText>, condition: C) {
        self.check(text.into(), condition, true);
    }

    /// 两个分支共用前驱，后面的步骤等待双方完成。可嵌套多个分支。
    pub fn parallel(&mut self, left: impl FnOnce(&mut Self), right: impl FnOnce(&mut Self)) {
        let before = self.tail.clone();
        left(self);
        let mut branches = std::mem::replace(&mut self.tail, before);
        right(self);
        branches.append(&mut self.tail);
        branches.sort_unstable();
        branches.dedup();
        self.tail = branches;
    }

    fn check<C: Condition<M>>(&mut self, text: ConditionText, c: C, wait: bool) -> usize {
        let id = self.steps.len();
        let operation = if wait {
            Operation::Wait(c.predicate())
        } else {
            Operation::Check(c.predicate())
        };
        let step = Step {
            label: text.title,
            explanation: text.explanation,
            voice: None,
            operation,
            after: self.tail.clone(),
            guard: self.guard,
            targets: vec![],
            emits: vec![],
        };
        let system = move |world: &World| {
            let run = world.resource::<Invocation<M>>();
            let pass = c.check(&run.message, world);
            if pass || !wait {
                run.finish(id, pass);
            }
        };
        self.add(step, system);
        id
    }

    fn add<P>(
        &mut self,
        step: Step,
        system: impl IntoScheduleConfigs<bevy::ecs::system::ScheduleSystem, P>,
    ) {
        let id = self.steps.len();
        let mut set = Slot(id).into_configs();
        for &prior in &step.after {
            set = set.after(Slot(prior));
        }
        let guard = step.guard;
        let after = step.after.clone();
        self.schedule.configure_sets(
            set.run_if(move |run: Res<Invocation<M>>| run.ready(id, &after, guard)),
        );
        self.schedule.add_systems(system.in_set(Slot(id)));
        self.steps.push(step);
        self.tail = vec![id];
    }
}
