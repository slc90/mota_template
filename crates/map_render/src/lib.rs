//! Viewer 和 Player 共用的地图渲染。地图左下角是局部原点，X 向右、Y 向上。
//!
//! 在创建地图前添加 [`MapRenderPlugin`]。地图根实体挂载 [`MapSize`](mota_map::MapSize)，
//! 直接子实体用 [`GridPosition`](mota_map::GridPosition) 和 [`GridSize`](mota_map::GridSize) 描述占用范围。
//! 用 [`show_map`] 和 [`hide_map`] 管理对象的渲染子树，相机由使用方管理。

mod alignment;
mod animation;
mod dx12;
mod order;
mod plugin;
mod visual;

pub use alignment::{CellSize, SpriteOffset, UpdateOffsets};
pub use animation::{AnimateMap, MapAnimation};
pub use dx12::prepare_sprite_shader;
pub use order::RenderOrder;
pub use plugin::MapRenderPlugin;
pub use visual::{Appearance, IdleAnimation, MapSprite, SpriteSize, hide_map, show_map};
