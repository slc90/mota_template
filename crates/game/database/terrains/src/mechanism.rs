use crate::TerrainDefinition;
use bevy::{
    ecs::{lifecycle::HookContext, world::DeferredWorld},
    prelude::*,
};
use mota_animation::Source;
use mota_appearance::{Appearance, RenderOrder};
use mota_image::{ImageInfo, terrains::*};
use mota_object::{DatabaseObject, Passage};

/// 机关种类和固定参数。状态改变时保留地图上的原对象和事件标记。
#[derive(Component, Clone, Copy, Reflect, PartialEq, Eq)]
#[reflect(Component)]
pub enum Mechanism {
    /// 站上后压下的踏板。
    Plate,
    /// 碰触时切换的开关。
    Switch,
    /// 可反复开闭的闸门。
    Gate,
    /// 伸出时每次踩中的伤害。
    Spikes(u32),
}

impl Mechanism {
    /// 两种状态分别使用的图片。
    pub fn image(self, active: bool) -> ImageInfo {
        match self {
            Self::Plate => {
                if active {
                    PLATE_DOWN
                } else {
                    PLATE_UP
                }
            }
            Self::Switch => {
                if active {
                    SWITCH_ON
                } else {
                    SWITCH_OFF
                }
            }
            Self::Gate => {
                if active {
                    GATE_OPEN
                } else {
                    IRON_DOOR
                }
            }
            Self::Spikes(_) => {
                if active {
                    SPIKES_UP
                } else {
                    SPIKES_DOWN
                }
            }
        }
    }

    pub(crate) fn order(self) -> RenderOrder {
        match self {
            Self::Plate | Self::Spikes(_) => RenderOrder::Background(1),
            Self::Gate | Self::Switch => RenderOrder::Normal(10),
        }
    }
}

/// 踏板按下、开关打开、闸门升起或地刺伸出时为真。
#[derive(Component, Clone, Copy, Reflect, serde::Serialize, serde::Deserialize)]
#[component(immutable, on_insert = sync)]
#[reflect(Component)]
pub struct Active(pub bool);

// 初次放置、事件改变、快照恢复均由同一状态得到外观和通行规则。
fn sync(mut world: DeferredWorld, HookContext { entity, .. }: HookContext) {
    let (&device, &Active(active)) = world.entity(entity).components::<(&Mechanism, &Active)>();
    let mut commands = world.commands();
    let mut object = commands.entity(entity);
    object.insert(Appearance(Source::Image(device.image(active))));
    match device {
        Mechanism::Switch => {
            object.insert(Passage::OnBump);
        }
        Mechanism::Gate if active => {
            object.remove::<Passage>();
        }
        Mechanism::Gate => {
            object.insert(Passage::Blocked);
        }
        _ => {}
    }
}

/// 压力踏板。
#[derive(Component, Default)]
pub struct Plate;
impl DatabaseObject for Plate {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition = TerrainDefinition::Device(Mechanism::Plate, false);
}

/// 拨动开关，类型参数指定是否初始打开。
#[derive(Component, Default)]
pub struct Switch<const ON: bool = false>;
impl<const ON: bool> DatabaseObject for Switch<ON> {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition = TerrainDefinition::Device(Mechanism::Switch, ON);
}

/// 机关闸门。
#[derive(Component, Default)]
pub struct Gate;
impl DatabaseObject for Gate {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition = TerrainDefinition::Device(Mechanism::Gate, false);
}

/// 地刺。类型参数指定每次伤害和是否初始伸出。
#[derive(Component, Default)]
pub struct Spikes<const DAMAGE: u32, const RAISED: bool = true>;
impl<const DAMAGE: u32, const RAISED: bool> DatabaseObject for Spikes<DAMAGE, RAISED> {
    type Definition = TerrainDefinition;
    const DEFINITION: TerrainDefinition =
        TerrainDefinition::Device(Mechanism::Spikes(DAMAGE), RAISED);
}

/// 本塔走廊每次造成 8 点伤害的地刺。
pub type CorridorSpikes = Spikes<8>;
