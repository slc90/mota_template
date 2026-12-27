use crate::{
    Flow, FlowInfo, GameEvent,
    flow::Slot,
    runtime::{self, EventSchedule},
};
use bevy::prelude::*;
use std::{any::TypeId, collections::HashMap};

struct Definition {
    info: FlowInfo,
    schedule: Schedule,
    install: fn(&mut App, usize),
}

/// 工程集中导出的调度集合。一次装配可以用于游戏执行或只读检查。
#[derive(Default)]
pub struct EventRegistry(Vec<Definition>);

impl EventRegistry {
    /// 注册一种消息及对应流程，分组按工程书写顺序展示。
    pub fn define<M: GameEvent>(
        &mut self,
        groups: &[&'static str],
        build: impl FnOnce(&mut Flow<M>),
    ) -> Result {
        let id = TypeId::of::<M>();
        if self.0.iter().any(|d| d.info.id == id) {
            return Err(format!("重复定义事件 {}", std::any::type_name::<M>()).into());
        }
        let mut schedule = Schedule::new(EventSchedule(id));
        let mut steps = Vec::new();
        build(&mut Flow::new(&mut schedule, &mut steps));
        self.0.push(Definition {
            info: FlowInfo {
                id,
                title: M::TITLE,
                groups: groups.to_vec(),
                steps,
            },
            schedule,
            install: runtime::install::<M>,
        });
        Ok(())
    }

    /// 向游戏安装独立调度和消息接收器。
    pub fn install(self, app: &mut App) {
        let mut flows = Vec::new();
        for definition in self.0 {
            (definition.install)(app, definition.info.steps.len());
            app.add_schedule(definition.schedule);
            flows.push(definition.info);
        }
        app.add_systems(
            PreUpdate,
            (move |index: Res<mota_map_index::MapIndex>| -> Result {
                for flow in &flows {
                    flow.validate(&index)?;
                }
                Ok(())
            })
            .run_if(resource_exists_and_changed::<mota_map_index::MapIndex>),
        );
    }

    /// 从实际调度的集合依赖取得连线，初始化时不执行任何系统。
    pub fn inspect(self, world: &mut World) -> Result<Vec<FlowInfo>> {
        self.0
            .into_iter()
            .map(|mut d| {
                d.schedule
                    .initialize(world)
                    .map_err(|e| format!("无法初始化事件调度 {:?}：{e:?}", d.info.title))?;
                let graph = d.schedule.graph();
                let mut slots = HashMap::new();
                for (i, step) in d.info.steps.iter_mut().enumerate() {
                    let key = graph
                        .system_sets
                        .get_key(Slot(i).intern())
                        .ok_or("调度缺少事件步骤")?;
                    slots.insert(key, i);
                    step.after.clear();
                }
                for (a, b) in graph.dependency().graph().all_edges() {
                    if let (Some(a), Some(b)) = (a.as_set(), b.as_set())
                        && let (Some(&from), Some(&to)) = (slots.get(&a), slots.get(&b))
                    {
                        d.info.steps[to].after.push(from);
                    }
                }
                for step in &mut d.info.steps {
                    step.after.sort_unstable();
                }
                Ok(d.info)
            })
            .collect()
    }
}
