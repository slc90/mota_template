use bevy::prelude::*;
use mota_animation::{Animation, Source};

/// 对象定义提供的静态外观，进入楼层时才解析图片句柄。
#[derive(Component)]
pub struct Appearance(pub Source);

/// 指定地图上的显示宽高，省略时使用素材帧的原始尺寸。
#[derive(Component)]
pub struct SpriteSize(pub Vec2);

/// 播放进度由当前画面的渲染子实体持有。
#[derive(Component)]
pub struct IdleAnimation(pub Animation);

/// 数值越大，优先级越高。未指定时按 `Normal(0)` 绘制。
/// 绘制顺序与 Viewer 的查看图层相互独立。
#[derive(Component, Reflect, Clone, Copy, Debug, PartialEq, Eq)]
#[reflect(Component, Default)]
pub enum RenderOrder {
    /// 始终在普通对象下方，只比较优先级。例如地毯可以覆盖石板地面。
    Background(u16),
    /// 底行越低越靠前。底行相同时再比较优先级，例如怪物可以遮住钥匙。
    Normal(u16),
}

impl Default for RenderOrder {
    fn default() -> Self {
        Self::Normal(0)
    }
}
