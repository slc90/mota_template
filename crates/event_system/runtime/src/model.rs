use bevy::{
    ecs::system::{SystemParam, SystemParamItem},
    prelude::*,
};
use mota_map_index::{InstanceHandle, MapIndex};
use std::{any::TypeId, fmt::Display};

/// 游戏消息。标题只决定 Viewer 是否收录这类事件。
pub trait GameEvent: Message + Clone {
    /// 事件的显示名称，未标记时隐藏整个流程。
    const TITLE: Option<&'static str>;
}

/// 可以作为消息来源或行为目标的地图角色。
pub trait EventTarget: Component + Display {}

/// 具体角色的名称注册项。
pub struct TargetRegistration {
    id: fn() -> TypeId,
    name: &'static str,
}
inventory::collect!(TargetRegistration);
impl TargetRegistration {
    /// 供派生宏绑定标记类型。
    pub const fn of<T: EventTarget>(name: &'static str) -> Self {
        Self {
            id: TypeId::of::<T>,
            name,
        }
    }
}

/// 一个行为按角色匹配单个或全部实例。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Target {
    /// 目标角色的组件类型。
    pub role: TypeId,
    /// 是否要求目标唯一。
    single: bool,
    required: Option<(TypeId, &'static str)>,
}
impl Target {
    /// 匹配唯一目标。
    pub fn one<T: EventTarget>() -> Self {
        Self {
            role: TypeId::of::<T>(),
            single: true,
            required: None,
        }
    }
    /// 匹配该角色的全部实例。
    pub fn all<T: EventTarget>() -> Self {
        Self {
            role: TypeId::of::<T>(),
            single: false,
            required: None,
        }
    }
    /// 限定角色所在的对象必须具备具体游戏组件。
    pub fn requiring<T: Component>(mut self) -> Self {
        self.required = Some((TypeId::of::<T>(), std::any::type_name::<T>()));
        self
    }
    /// 读取注册时指定的显示名称。
    pub fn name(self) -> &'static str {
        inventory::iter::<TargetRegistration>
            .into_iter()
            .find(|r| (r.id)() == self.role)
            .map_or("地图对象", |r| r.name)
    }
    /// 在静态地图目录中解析目标，拒绝缺失或者歧义的唯一目标。
    pub fn resolve(self, index: &MapIndex) -> Result<&[InstanceHandle]> {
        let found = index.matching(self.role);
        if found.is_empty() || (self.single && found.len() != 1) {
            let locations = found
                .iter()
                .filter_map(|id| {
                    let o = index.get(*id)?;
                    Some(format!(
                        "{} ({}, {})",
                        index.path(id.map)?,
                        o.position.x,
                        o.position.y
                    ))
                })
                .collect::<Vec<_>>()
                .join("、");
            return Err(format!(
                "目标「{}」需要{}，实际匹配 {} 个 {locations}",
                self.name(),
                if self.single {
                    "一个实例"
                } else {
                    "至少一个实例"
                },
                found.len()
            )
            .into());
        }
        if let Some((ty, name)) = self.required {
            let valid = index.matching(ty);
            for &id in found {
                if !valid.contains(&id) {
                    let object = index.get(id).ok_or("缺少目标对象")?;
                    return Err(format!(
                        "「{}」匹配到的{}「{}」({}, {}) 缺少组件 {name}",
                        self.name(),
                        index.path(id.map).unwrap_or_default(),
                        object.name,
                        object.position.x,
                        object.position.y
                    )
                    .into());
                }
            }
        }
        Ok(found)
    }
}

/// 可读描述取自行为或条件实例。
pub trait Describe: Send + Sync + 'static {
    /// 带入本次使用的实际参数。
    fn describe(&self) -> String;
}

/// 声明后续消息与来源的关系。
#[derive(Clone)]
pub struct Emission {
    /// 后续消息类型。
    pub event: TypeId,
    /// 指定来源对象，缺省时沿用事件来源。
    pub source: Option<Target>,
}
impl Emission {
    /// 引用由此行为产生的消息。
    pub fn of<M: GameEvent>(source: Option<Target>) -> Self {
        Self {
            event: TypeId::of::<M>(),
            source,
        }
    }
}

/// 单个行为由一个具有独立参数访问权限的 Bevy 系统执行。
pub trait Action<M: GameEvent>: Describe {
    /// 当前步骤需要的系统参数。
    type Params: SystemParam + 'static;
    /// 在本次事件的上下文中执行。
    fn execute(&self, message: &M, params: SystemParamItem<'_, '_, Self::Params>) -> Result;
    /// 该行为携带的对白录音，供查看器直接试听。
    fn voice(&self) -> Option<mota_audio::EmbeddedAudio> {
        None
    }
    /// 将地图实例与本步骤关联。
    fn targets(&self) -> Vec<Target> {
        Vec::new()
    }
    /// 可能发出的消息，供跨流程导航使用。
    fn emits(&self) -> Vec<Emission> {
        Vec::new()
    }
}
