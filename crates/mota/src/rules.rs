//! Bevy plugins install typed resolvers before play. Rules run in registration
//! order on the candidate snapshot, never on UI state or an ambient variable table.
use crate::{
    battle::{self, Enemy},
    gear::Hero,
    world::*,
};
use bevy::prelude::*;
use serde::Serialize;
pub trait State:
    Clone + PartialEq + Default + std::fmt::Debug + Serialize + Send + Sync + 'static
{
}
impl<S: Clone + PartialEq + Default + std::fmt::Debug + Serialize + Send + Sync + 'static> State
    for S
{
}
#[derive(Clone, Debug, Serialize)]
pub struct Snapshot<S> {
    pub run: Run,
    pub local: S,
}
#[derive(Clone, Debug, Serialize)]
pub struct Trace {
    pub floor: usize,
    pub at: usize,
    pub rule: String,
    pub detail: String,
    pub walk: bool,
}
pub struct RuleInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub when: &'static str,
    pub effect: &'static str,
    pub floors: Vec<usize>,
}
impl RuleInfo {
    pub fn new(
        id: &'static str,
        name: &'static str,
        when: &'static str,
        effect: &'static str,
        floors: &[usize],
    ) -> Self {
        Self {
            id,
            name,
            when,
            effect,
            floors: floors.into(),
        }
    }
}
pub type React<S> = fn(&Project, &mut Run, &mut S, &Fact) -> Result<(), String>;
pub type Guard<S> = fn(&Project, &Run, &S, &Action) -> Result<(), String>;
type Battle = fn(&mut Hero, &Enemy) -> Result<String, String>;
type Item = fn(&mut Hero, u8) -> Result<String, String>;
type Use = fn(&mut Hero, usize) -> Result<String, String>;
#[derive(Resource, Default)]
pub struct Rules<S: State> {
    pub info: Vec<RuleInfo>,
    after: Vec<(usize, React<S>)>,
    before: Vec<(usize, Guard<S>)>,
    pub(crate) battle: Option<Battle>,
    pub(crate) item: Option<Item>,
    pub(crate) use_item: Option<Use>,
    pub(crate) shop: Option<Use>,
}
impl<S: State> Rules<S> {
    pub fn register(&mut self, info: RuleInfo) -> usize {
        let i = self.info.len();
        assert!(
            !self.info.iter().any(|v| v.id == info.id),
            "duplicate rule {}",
            info.id
        );
        self.info.push(info);
        i
    }
    pub fn before(&mut self, info: RuleInfo, guard: Guard<S>) {
        let i = self.register(info);
        self.before.push((i, guard));
    }
    pub fn after(&mut self, info: RuleInfo, react: React<S>) {
        let i = self.register(info);
        self.after.push((i, react));
    }
    fn active(&self, i: usize, f: usize) -> bool {
        let list = &self.info[i].floors;
        list.is_empty() || list.contains(&f)
    }
    pub(crate) fn guard(&self, p: &Project, s: &Snapshot<S>, a: &Action) -> Result<(), String> {
        for &(i, g) in &self.before {
            if self.active(i, s.run.floor) {
                g(p, &s.run, &s.local, a)?
            }
        }
        Ok(())
    }
    pub(crate) fn emit(
        &self,
        p: &Project,
        s: &mut Snapshot<S>,
        fact: Fact,
        trace: &mut Vec<Trace>,
    ) -> Result<(), String> {
        let r = &mut s.run;
        let source = match fact {
            Fact::Defeated { .. } => "combat",
            Fact::Picked { .. } | Fact::Used(_) | Fact::Bought(_) => "inventory",
            Fact::Choice { .. } | Fact::Closed => "sequence",
            _ => "grid",
        };
        let at = match fact {
            Fact::Defeated { at, .. }
            | Fact::Interact { at, .. }
            | Fact::Picked { at, .. }
            | Fact::Opened { at, .. } => at,
            Fact::Pushed { to } => to,
            _ => r.pos,
        };
        trace.push(Trace {
            floor: r.floor,
            at,
            rule: source.into(),
            walk: matches!(fact, Fact::Moved { .. }),
            detail: format!("{fact:?}"),
        });
        for &(i, react) in &self.after {
            if !self.active(i, r.floor) {
                continue;
            }
            let old = (r.clone(), s.local.clone());
            let before = r.log.first().cloned();
            react(p, r, &mut s.local, &fact)?;
            if *r != old.0 || s.local != old.1 {
                trace.push(Trace {
                    floor: r.floor,
                    at,
                    rule: self.info[i].id.into(),
                    walk: false,
                    detail: if before.as_ref() != r.log.first() {
                        r.log.first().cloned().unwrap_or_default()
                    } else {
                        self.info[i].effect.to_string()
                    },
                });
            }
        }
        for key in r.scene.iter().chain(r.end.iter()) {
            if !p.scenes.contains_key(key) {
                return Err(format!("缺少文本段落：{key}"));
            }
        }
        Ok(())
    }
}
/// Composition functions are Bevy plugins; select only the capabilities the project needs.
pub fn core<S: State>(app: &mut App) {
    let mut rules = Rules::<S>::default();
    rules.register(RuleInfo::new(
        "grid",
        "空间",
        "移动、推物或地图切换",
        "按实际步序结算地形和对象",
        &[],
    ));
    rules.register(RuleInfo::new(
        "sequence",
        "叙事",
        "确认或选择",
        "保留必须回答的分歧，表现可快进",
        &[],
    ));
    app.insert_resource(rules);
}
pub fn combat<S: State>(app: &mut App) {
    let mut r = app.world_mut().resource_mut::<Rules<S>>();
    r.battle = Some(battle::fight);
    r.register(RuleInfo::new(
        "combat",
        "战斗",
        "进入怪物格",
        "血量、经验、能量、金币；成功才清除对象",
        &[],
    ));
}
pub fn inventory<S: State>(app: &mut App) {
    let mut r = app.world_mut().resource_mut::<Rules<S>>();
    r.item = Some(Hero::take);
    r.use_item = Some(Hero::use_item);
    r.shop = Some(Hero::buy);
    r.register(RuleInfo::new(
        "inventory",
        "背包与商店",
        "拾取、装备、准备技能或购买",
        "物品归持有人；只从局内装备计算属性",
        &[],
    ));
}
