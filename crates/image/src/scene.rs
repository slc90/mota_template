use crate::{AtlasInfo, AtlasLayout, ImageInfo, LoadedImages};
use bevy::{
    ecs::template::template,
    prelude::*,
    scene::{ResolveContext, ResolveSceneError, ResolvedScene},
};

// 所有外观共用同一个模板类型，后续 BSN 定义可以覆盖前面的外观。
// 场景实例化时才查找句柄，数据库常量无需持有运行时资源。
fn sprite_scene(path: &'static str, frame: Option<(AtlasLayout, usize)>) -> impl Scene {
    let sprite = template(move |context| {
        let loaded = context
            .entity
            .world()
            .get_resource::<LoadedImages>()
            .ok_or("缺少 mota_image::ImagePlugin")?;
        loaded.sprite(path, frame)
    });
    bsn! { ~{sprite} }
}

impl Scene for ImageInfo {
    fn resolve(
        self,
        context: &mut ResolveContext,
        scene: &mut ResolvedScene,
    ) -> Result<(), ResolveSceneError> {
        sprite_scene(self.image.path, None).resolve(context, scene)
    }
}

impl AtlasInfo {
    /// 选择从 0 开始的帧，例如 `bsn! { @{GREEN_SLIME.frame(2)} }` 显示第三帧。
    pub fn frame(self, index: usize) -> impl Scene {
        sprite_scene(self.image.path, Some((self.layout, index)))
    }
}

impl Scene for AtlasInfo {
    fn resolve(
        self,
        context: &mut ResolveContext,
        scene: &mut ResolvedScene,
    ) -> Result<(), ResolveSceneError> {
        self.frame(0).resolve(context, scene)
    }
}
