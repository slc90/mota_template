//! 勇士和怪物按需组合的属性。
use bevy::prelude::*;
use mota_details::ViewerDetails;

/// 等级。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect, ViewerDetails)]
#[reflect(Component)]
pub struct Level(#[viewer("等级")] pub u32);

/// 生命。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect, ViewerDetails)]
#[reflect(Component)]
pub struct Health(#[viewer("生命")] pub u32);

/// 攻击。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect, ViewerDetails)]
#[reflect(Component)]
pub struct Attack(#[viewer("攻击")] pub u32);

/// 防御。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect, ViewerDetails)]
#[reflect(Component)]
pub struct Defense(#[viewer("防御")] pub u32);

/// 护盾。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect, ViewerDetails)]
#[reflect(Component)]
pub struct Shield(#[viewer("护盾")] pub u32);

/// 经验。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect, ViewerDetails)]
#[reflect(Component)]
pub struct Experience(#[viewer("经验")] pub u32);

/// 金币。
#[derive(serde::Serialize, serde::Deserialize, Component, Clone, Copy, Reflect, ViewerDetails)]
#[reflect(Component)]
pub struct Gold(#[viewer("金币")] pub u32);
