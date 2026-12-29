use crate::{AtlasFrame, loader::Layouts};
use bevy::{
    ecs::template::template,
    prelude::*,
    scene::{ResolveContext, ResolveSceneError, ResolvedScene},
};
use mota_image::LoadedImages;

impl Scene for AtlasFrame {
    fn resolve(
        self,
        context: &mut ResolveContext,
        scene: &mut ResolvedScene,
    ) -> Result<(), ResolveSceneError> {
        let sprite = template(move |context| self.sprite(context.entity.world()));
        bsn! { ~{sprite} }.resolve(context, scene)
    }
}

impl AtlasFrame {
    /// 用已加载的原图和布局创建精灵，供静态外观和动画帧共用。
    pub fn sprite(self, world: &World) -> Result<Sprite> {
        let Self { atlas, index } = self;
        let path = atlas.image.image.path;
        let image = world
            .resource::<LoadedImages>()
            .image(atlas.image)
            .ok_or_else(|| format!("图集原图未加载：{path}，帧索引 {index}"))?;
        let layout = world.resource::<Layouts>().get(atlas).ok_or_else(|| {
            format!(
                "图集 {path} 缺少有效布局 {:?}，帧索引 {index}",
                atlas.layout
            )
        })?;
        let count = atlas.layout.columns as usize * atlas.layout.rows as usize;
        if self.cell().is_none() {
            return Err(format!("图集 {path} 只有 {count} 帧，无法显示索引 {index}").into());
        }
        Ok(Sprite::from_atlas_image(
            image.clone(),
            TextureAtlas {
                layout: layout.clone(),
                index,
            },
        ))
    }
}
